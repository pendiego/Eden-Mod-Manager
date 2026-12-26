//! Perfis de mods por jogo: guardam as pastas ativas e trocam todas de uma vez.
//! Só mexe em mods do manifesto; pasta que não existe mais é ignorada e mod instalado depois fica desativado ao aplicar.
use crate::emu::Kind;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::AppHandle;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    emu: Kind,
    tid: String,
    name: String,
    folders: Vec<String>,
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(crate::app_dir(app, crate::Dir::Data)?.join("profiles.json"))
}

fn load(app: &AppHandle) -> Result<Vec<Profile>, String> {
    match std::fs::read(path(app)?) {
        Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("Falha ao ler perfis: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("Falha ao ler perfis: {e}")),
    }
}

fn save(app: &AppHandle, list: &[Profile]) -> Result<(), String> {
    crate::install::write_json(&path(app)?, &list, "perfis")
}

fn same_game(p: &Profile, emu: Kind, tid: &str) -> bool {
    p.emu == emu && p.tid.eq_ignore_ascii_case(tid)
}

/// Mudanças de estado para chegar de `current` até `on`: só o que muda, desativações primeiro.
fn changes(current: Vec<(String, bool)>, on: &[String]) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = current
        .into_iter()
        .filter_map(|(folder, enabled)| {
            let want = on.contains(&folder);
            (want != enabled).then_some((folder, want))
        })
        .collect();
    out.sort_by_key(|(_, want)| *want);
    out
}

#[tauri::command]
pub fn list_profiles(app: AppHandle, tid: String) -> Result<Vec<Profile>, String> {
    crate::emu::check_tid(&tid)?;
    let emu = crate::resolve_emu(&app)?;
    Ok(load(&app)?.into_iter().filter(|p| same_game(p, emu.kind, &tid)).collect())
}

#[tauri::command]
pub async fn save_profile(app: AppHandle, tid: String, name: String) -> Result<(), String> {
    crate::emu::check_tid(&tid)?;
    let tid = tid.to_ascii_uppercase();
    let name = name.trim().to_string();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("Nome de perfil inválido".into());
    }
    let emu = crate::resolve_emu(&app)?;
    let folders: Vec<String> = crate::install::list_installed(app.clone(), tid.clone())?
        .into_iter()
        .filter(|i| i.enabled && i.item.destination != crate::install::Destination::Save)
        .map(|i| i.item.folder)
        .collect();
    let mut list = load(&app)?;
    let profile = Profile { emu: emu.kind, tid: tid.clone(), name: name.clone(), folders };
    match list.iter_mut().find(|p| same_game(p, emu.kind, &tid) && p.name == name) {
        Some(slot) => *slot = profile,
        None => list.push(profile),
    }
    save(&app, &list)
}

#[tauri::command]
pub fn delete_profile(app: AppHandle, tid: String, name: String) -> Result<(), String> {
    crate::emu::check_tid(&tid)?;
    let emu = crate::resolve_emu(&app)?;
    let mut list = load(&app)?;
    let before = list.len();
    list.retain(|p| !(same_game(p, emu.kind, &tid) && p.name == name));
    if list.len() != before {
        save(&app, &list)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn apply_profile(app: AppHandle, tid: String, name: String) -> Result<(), String> {
    crate::emu::check_tid(&tid)?;
    let emu = crate::resolve_emu(&app)?;
    if emu.is_running() {
        return Err("Feche o emulador antes de trocar de perfil.".into());
    }
    let profile = load(&app)?
        .into_iter()
        .find(|p| same_game(p, emu.kind, &tid) && p.name == name)
        .ok_or("Perfil não encontrado")?;
    let current: Vec<(String, bool)> = crate::install::list_installed(app.clone(), tid.clone())?
        .into_iter()
        .filter(|i| i.item.destination != crate::install::Destination::Save)
        .map(|i| (i.item.folder, i.enabled))
        .collect();
    for (folder, enabled) in changes(current, &profile.folders) {
        crate::install::set_mod_enabled(app.clone(), tid.clone(), folder, enabled).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_only_touches_differences_and_disables_first() {
        let current = vec![
            ("A".to_string(), true),
            ("B".to_string(), false),
            ("C".to_string(), true),
            ("D".to_string(), false),
        ];
        let on = vec!["B".to_string(), "C".to_string(), "sumiu".to_string()];
        assert_eq!(
            changes(current, &on),
            vec![("A".to_string(), false), ("B".to_string(), true)]
        );
        assert!(changes(vec![("A".into(), true)], &["A".into()]).is_empty());
        assert!(changes(vec![("A".into(), true)], &[]).contains(&("A".into(), false)));
    }
}
