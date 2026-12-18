//! Front-end preferences, beside the client's own config in the same directory. Until
//! 2026-10-02 the theme was a field of the client's `config.json`; the client crate knows no
//! theme, so it lives in its own file now (an old `config.json` theme is not carried over).

use serde::{Deserialize, Serialize};

use super::ThemeMode;

#[derive(Debug, Default, Serialize, Deserialize)]
struct UiPrefs {
    #[serde(default)]
    theme: ThemeMode,
}

/// JSON by rule 6's exception: `ui.json` is a preference file a person may edit by hand.
fn prefs_path() -> anyhow::Result<std::path::PathBuf> {
    Ok(construct_client::config::config_dir()?.join("ui.json"))
}

/// The saved theme, or the default when there is none or it cannot be read. With nothing
/// saved, `NO_COLOR` in the environment picks Mono: a person who asked for no colour still
/// gets the interface, because Mono carries state by shape and word.
pub fn load_theme() -> ThemeMode {
    let saved = prefs_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<UiPrefs>(&s).ok())
        .map(|p| p.theme);
    match saved {
        Some(theme) => theme,
        None if std::env::var_os("NO_COLOR").is_some() => ThemeMode::Mono,
        None => ThemeMode::default(),
    }
}

pub fn save_theme(theme: ThemeMode) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(&UiPrefs { theme })?;
    std::fs::write(prefs_path()?, json)?;
    Ok(())
}
