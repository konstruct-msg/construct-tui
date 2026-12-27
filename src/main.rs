mod event;
mod tui;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::EnvFilter;

use construct_client::config::{self, TransportConfig, load_config};
use construct_screens::{App, AppConfig};

#[derive(Parser)]
#[command(
    name = "construct-tui",
    about = "Construct — E2EE messenger for the terminal"
)]
struct Cli {
    /// Override the server URL from config (e.g. https://ams.konstruct.cc:443)
    #[arg(long)]
    server: Option<String>,

    /// Parsed-only bridge setting reserved for future VEIL transport.
    /// Currently does not change network behaviour.
    #[arg(long)]
    bridge: Option<String>,

    /// Parsed-only SNI setting reserved for future VEIL transport.
    /// Currently does not change network behaviour.
    #[arg(long)]
    bridge_tls_sni: Option<String>,

    /// Disable session encryption at-rest.
    /// Has the same effect as the CONSTRUCT_NO_ENCRYPT environment variable.
    #[arg(long)]
    no_encrypt: bool,

    /// Parsed-only headless flag. The Ratatui UI still starts today.
    #[arg(long)]
    headless: bool,

    /// Parsed-only custom config path. The default config path is still used today.
    #[arg(long)]
    config: Option<String>,

    /// Force post-quantum (Kyber-768 PQXDH) key agreement.
    ///
    /// This binary must be built with the 'post-quantum' feature to use this option.
    /// If not compiled in, the flag will print a rebuild hint and exit.
    ///
    /// To build a PQ-enabled binary:
    ///   cargo build --profile release-pq --features post-quantum
    #[arg(long)]
    post_quantum: bool,

    /// Log level: error, warn, info, debug, trace (default: info).
    /// Logs are written to ~/.local/share/construct-tui/konstruct.log.
    /// Also respects the RUST_LOG environment variable.
    #[arg(long, default_value = "info")]
    log_level: String,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Delete the local session and all keys, then exit.
    Logout,
    /// Print the path to the log file and exit.
    LogPath,
}

#[tokio::main]
async fn main() -> Result<()> {
    // rustls CryptoProvider is installed in GrpcClient::new.

    let cli = Cli::parse();

    // Handle subcommands before touching the TUI.
    match cli.command {
        Some(Commands::Logout) => {
            config::clear_session()?;
            eprintln!("Session cleared. All local keys deleted.");
            return Ok(());
        }
        Some(Commands::LogPath) => {
            let path = log_file_path();
            println!("{}", path.display());
            return Ok(());
        }
        None => {}
    }

    // ── Logging ──────────────────────────────────────────────────────────────
    // TUI owns the terminal so we can't print to stderr — write to a log file.
    let log_path = log_file_path();
    if let Some(parent) = log_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let log_file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;

    let level: LevelFilter = cli.log_level.parse().unwrap_or(LevelFilter::INFO);

    // RUST_LOG overrides --log-level when set
    let filter = EnvFilter::builder()
        .with_default_directive(level.into())
        .from_env_lossy();

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(log_file)
        .with_ansi(false)
        .init();

    tracing::info!(
        log_file = %log_path.display(),
        version = env!("CARGO_PKG_VERSION"),
        "konstruct starting"
    );

    // --post-quantum: verify the feature is compiled in; show a helpful error if not.
    if cli.post_quantum {
        #[cfg(not(feature = "post-quantum"))]
        {
            eprintln!(
                "error: this binary was not compiled with post-quantum support.\n\
                 \n\
                 To build a PQ-enabled binary, run:\n\
                 \n  cargo build --profile release-pq --features post-quantum\n\
                 \n\
                 RPi 3B+ and newer handle Kyber-768 handshake in ~2–3 s.\n\
                 RPi Zero W may take up to 60 s — this is expected."
            );
            std::process::exit(1);
        }
        #[cfg(feature = "post-quantum")]
        {
            tracing::info!("post-quantum mode: Kyber-768 PQXDH active");
        }
    }

    // Load persisted config and apply CLI overrides.
    let file_config = load_config().unwrap_or_default();

    let transport = if let Some(bridge_line) = cli.bridge {
        if let Some(sni) = cli.bridge_tls_sni {
            TransportConfig::Obfs4Tls {
                bridge_line,
                tls_server_name: sni,
            }
        } else {
            TransportConfig::Obfs4 { bridge_line }
        }
    } else {
        file_config.transport.clone()
    };

    let server_url = cli.server.unwrap_or(file_config.server);
    let no_encrypt = cli.no_encrypt || std::env::var("CONSTRUCT_NO_ENCRYPT").is_ok();

    let cfg = AppConfig {
        server_url,
        transport,
        no_encrypt,
        pq_active: cli.post_quantum,
        theme: construct_screens::load_theme(),
    };

    let mut terminal = tui::init()?;
    let result = run(App::new(cfg), &mut terminal).await;
    tui::restore()?;

    tracing::info!("konstruct exiting");
    result
}

/// Draw, then wait for a key from the terminal or an event from the client — zero CPU when idle.
async fn run(mut app: App, terminal: &mut tui::Tui) -> Result<()> {
    app.start();
    let mut events = event::EventHandler::new();
    while app.is_running() {
        terminal.draw(|frame| app.render(frame))?;
        tokio::select! {
            Some(event) = events.next() => match event {
                event::Event::Key(key) => app.handle_key(key),
                event::Event::Paste(text) => app.handle_paste(&text),
                event::Event::Resize => {} // The next draw reads the terminal's new size.
            },
            wake = app.wake() => app.on_wake(wake),
        }
    }
    Ok(())
}

fn log_file_path() -> std::path::PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("construct-tui")
        .join("konstruct.log")
}
