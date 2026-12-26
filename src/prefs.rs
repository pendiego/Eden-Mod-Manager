use crate::app::{app_dir, AppHandle, Dir};
use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Preferências da interface, em `prefs.json` na pasta de configuração.
/// Campo ausente usa o padrão; arquivo ausente ou inválido usa todos os padrões.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct UiPrefs {
    /// `None` = idioma do sistema.
    pub(crate) lang: Option<Lang>,
    pub(crate) mica: bool,
    pub(crate) auto_update: bool,
    pub(crate) guide_seen: bool,
    pub(crate) gb_all: bool,
    pub(crate) hide_nsfw: bool,
    pub(crate) fw_ok_dismissed: bool,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            lang: None,
            mica: true,
            auto_update: true,
            guide_seen: false,
            gb_all: false,
            hide_nsfw: true,
            fw_ok_dismissed: false,
        }
    }
}

fn read_ui(path: &Path) -> UiPrefs {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn write_ui(path: &Path, prefs: &UiPrefs) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(prefs)?)?;
    std::fs::rename(&tmp, path)
}

pub(crate) fn load_ui(app: &AppHandle) -> UiPrefs {
    app_dir(app, Dir::Config).map(|d| read_ui(&d.join("prefs.json"))).unwrap_or_default()
}

pub(crate) fn save_ui(app: &AppHandle, prefs: &UiPrefs) -> Result<(), String> {
    write_ui(&app_dir(app, Dir::Config)?.join("prefs.json"), prefs)
        .map_err(|e| format!("Falha ao salvar preferências: {e}"))
}

pub struct StorageInfo {
    pub(crate) cache_bytes: u64,
    pub(crate) tools_bytes: u64,
}

pub(crate) fn size(p: &std::path::Path) -> u64 {
    walkdir::WalkDir::new(p)
        .into_iter()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

fn remove(p: &std::path::Path, what: &str) -> Result<(), String> {
    let r = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) };
    match r {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Falha ao remover {what}: {e}")),
        _ => Ok(()),
    }
}

/// Só o que o app grava no cache, mais o `EBWebView` que o WebView2 deixava na mesma pasta
/// (o app não usa mais WebView2; "Limpar cache" recupera esse espaço).
fn cache_items(app: &AppHandle) -> Result<Vec<std::path::PathBuf>, String> {
    let d = crate::app::app_dir(app, crate::app::Dir::Cache)?;
    let mut items = vec![d.join("catalog.json"), d.join("covers")];
    #[cfg(windows)]
    items.push(d.join("EBWebView"));
    Ok(items)
}

fn tools_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    Ok(crate::app::app_dir(app, crate::app::Dir::Data)?.join("tools"))
}

pub(crate) fn storage_info(app: AppHandle) -> Result<StorageInfo, String> {
    Ok(StorageInfo {
        cache_bytes: cache_items(&app)?.iter().map(|p| size(p)).sum(),
        tools_bytes: size(&tools_dir(&app)?),
    })
}

/// Apaga catálogo em cache, capas e a sobra do WebView2. Não toca em manifesto de mods instalados (fica em `Dir::Data`).
pub(crate) fn clear_cache(app: AppHandle) -> Result<(), String> {
    cache_items(&app)?.iter().try_for_each(|p| remove(p, "cache"))
}

/// Remove as ferramentas NSZ baixadas; são baixadas de novo no próximo uso.
pub(crate) fn remove_tools(app: AppHandle) -> Result<(), String> {
    remove(&tools_dir(&app)?, "ferramentas")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("emm-prefs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn ui_prefs_missing_invalid_and_partial() {
        let d = dir("read");
        let f = d.join("prefs.json");
        assert_eq!(read_ui(&f), UiPrefs::default());
        std::fs::write(&f, b"{ nao e json").unwrap();
        assert_eq!(read_ui(&f), UiPrefs::default());
        std::fs::write(&f, br#"{"lang":"en","guideSeen":true,"autoUpdate":false}"#).unwrap();
        let want = UiPrefs { lang: Some(Lang::En), guide_seen: true, auto_update: false, ..UiPrefs::default() };
        assert_eq!(read_ui(&f), want);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn ui_prefs_save_replaces_file_and_leaves_no_tmp() {
        let d = dir("write");
        let f = d.join("config").join("prefs.json");
        write_ui(&f, &UiPrefs::default()).unwrap();
        let changed = UiPrefs { mica: false, hide_nsfw: false, lang: Some(Lang::Pt), ..UiPrefs::default() };
        write_ui(&f, &changed).unwrap();
        assert_eq!(read_ui(&f), changed);
        assert_eq!(std::fs::read_dir(f.parent().unwrap()).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(d);
    }
}
