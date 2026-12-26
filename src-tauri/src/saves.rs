//! Backups de save ao lado da pasta do save do jogo, no mesmo formato dos backups criados ao importar
//! um save: `<TID>_backup_<segundos>` (e ` (2)`, ` (3)`… quando repete o segundo).
use crate::install::{checked_path, copy_dir_all, unique_folder, TMP_PREFIX};
use crate::prefs::size;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use walkdir::WalkDir;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SaveBackup {
    pub id: String,
    pub created_at: u64,
    pub bytes: u64,
}

fn has_files(dir: &Path) -> bool {
    dir.is_dir()
        && WalkDir::new(dir).into_iter().filter_map(Result::ok).any(|e| e.file_type().is_file())
}

/// Copia o save atual para `<parent>/<TID>_backup_<segundos>`. `None` quando não há arquivo no save.
pub(crate) fn backup(game_dir: &Path, tid: &str) -> Result<Option<PathBuf>, String> {
    if !has_files(game_dir) {
        return Ok(None);
    }
    let parent = game_dir.parent().ok_or("Pasta pai de save inválida")?;
    let name = format!("{}_backup_{}", tid.to_ascii_uppercase(), crate::catalog::now_secs());
    let dir = parent.join(unique_folder(parent, &name));
    copy_dir_all(game_dir, &dir).map_err(|e| format!("Falha ao criar backup do save: {e}"))?;
    Ok(Some(dir))
}

/// Backups de `tid` na pasta pai do save, do mais novo para o mais antigo.
pub(crate) fn list(parent: &Path, tid: &str) -> Vec<SaveBackup> {
    let prefix = format!("{}_backup_", tid.to_ascii_uppercase());
    let mut out: Vec<SaveBackup> = std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            let rest = id.strip_prefix(&prefix)?;
            let created_at: u64 = rest.split(' ').next()?.parse().ok()?;
            Some(SaveBackup { bytes: size(&e.path()), id, created_at })
        })
        .collect();
    out.sort_by(|a, b| (b.created_at, &b.id).cmp(&(a.created_at, &a.id)));
    out
}

/// Restaura o backup `id` sobre `game_dir`. O save atual, se tiver arquivos, vira um novo backup.
pub(crate) fn restore(game_dir: &Path, tid: &str, id: &str) -> Result<(), String> {
    let parent = game_dir.parent().ok_or("Pasta pai de save inválida")?;
    let prefix = format!("{}_backup_", tid.to_ascii_uppercase());
    let backup_dir = match id.strip_prefix(&prefix).filter(|r| !r.is_empty()) {
        Some(_) => checked_path(parent, id).ok().filter(|p| p.is_dir()),
        None => None,
    }
    .ok_or("Backup não encontrado")?;
    std::fs::create_dir_all(parent).map_err(|e| format!("Falha ao restaurar save: {e}"))?;

    let stage = checked_path(parent, &format!("{TMP_PREFIX}restore-{tid}"))?;
    let _ = std::fs::remove_dir_all(&stage);
    if let Err(e) = copy_dir_all(&backup_dir, &stage) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("Falha ao restaurar save: {e}"));
    }

    let mut previous = None;
    if game_dir.exists() {
        let keep = has_files(game_dir);
        let name = format!("{}_backup_{}", tid.to_ascii_uppercase(), crate::catalog::now_secs());
        let aside = parent.join(unique_folder(parent, &name));
        if let Err(e) = std::fs::rename(game_dir, &aside) {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(format!("Falha ao restaurar save: {e}"));
        }
        previous = Some((aside, keep));
    }
    if let Err(e) = std::fs::rename(&stage, game_dir) {
        if let Some((aside, _)) = &previous {
            let _ = std::fs::rename(aside, game_dir);
        }
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("Falha ao restaurar save: {e}"));
    }
    if let Some((aside, false)) = previous {
        let _ = std::fs::remove_dir_all(aside);
    }
    Ok(())
}

fn for_game(app: &AppHandle, tid: String) -> Result<(crate::emu::Emu, PathBuf), String> {
    crate::emu::check_tid(&tid)?;
    let emu = crate::resolve_emu(app)?;
    let dir = emu.save_dir(&tid)?;
    Ok((emu, dir))
}

#[tauri::command]
pub async fn list_save_backups(app: AppHandle, tid: String) -> Result<Vec<SaveBackup>, String> {
    let (_, dir) = for_game(&app, tid.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        let parent = dir.parent().ok_or("Pasta pai de save inválida")?;
        Ok(list(parent, &tid))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn backup_save(app: AppHandle, tid: String) -> Result<(), String> {
    let (emu, dir) = for_game(&app, tid.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        if emu.is_running() {
            return Err("Feche o emulador antes de fazer backup ou restaurar um save.".into());
        }
        match backup(&dir, &tid)? {
            Some(_) => Ok(()),
            None => Err("Nenhum save encontrado para este jogo".into()),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn restore_save(app: AppHandle, tid: String, id: String) -> Result<(), String> {
    let (emu, dir) = for_game(&app, tid.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        if emu.is_running() {
            return Err("Feche o emulador antes de fazer backup ou restaurar um save.".into());
        }
        restore(&dir, &tid, &id)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn open_save_folder(app: AppHandle, tid: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let (_, dir) = for_game(&app, tid)?;
    let parent = dir.parent().ok_or("Pasta pai de save inválida")?;
    app.opener().open_path(parent.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TID: &str = "0100152000022000";

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("emm-saves-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn backup_then_restore_brings_old_progress_back_and_keeps_current_as_backup() {
        let root = test_dir("roundtrip");
        let game = root.join("profile").join(TID);
        let parent = game.parent().unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("userdata.dat"), b"OLD").unwrap();
        let old = backup(&game, TID).unwrap().unwrap();
        assert!(old.is_dir());
        assert!(list(parent, TID).len() == 1);

        std::fs::write(game.join("userdata.dat"), b"NEW").unwrap();
        std::fs::write(game.join("extra.bin"), b"x").unwrap();
        let id = list(parent, TID)[0].id.clone();
        restore(&game, TID, &id).unwrap();
        assert_eq!(std::fs::read(game.join("userdata.dat")).unwrap(), b"OLD");
        assert!(!game.join("extra.bin").exists());
        let backups = list(parent, TID);
        assert_eq!(backups.len(), 2);
        let kept: Vec<_> = backups.iter().map(|b| std::fs::read(parent.join(&b.id).join("userdata.dat")).unwrap()).collect();
        assert!(kept.iter().any(|c| c == b"NEW") && kept.iter().any(|c| c == b"OLD"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn restore_survives_missing_save_folder_and_lists_suffixed_names() {
        let root = test_dir("missing");
        let game = root.join("profile").join(TID);
        let parent = game.parent().unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("userdata.dat"), b"OLD").unwrap();
        let old = backup(&game, TID).unwrap().unwrap();
        let suffixed = parent.join(format!("{TID}_backup_1 (2)"));
        let _ = std::fs::rename(&old, &suffixed);
        std::fs::remove_dir_all(&game).unwrap();

        let backups = list(parent, TID);
        assert_eq!(backups.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), vec![format!("{TID}_backup_1 (2)")]);
        restore(&game, TID, &backups[0].id).unwrap();
        assert_eq!(std::fs::read(game.join("userdata.dat")).unwrap(), b"OLD");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn restore_rejects_foreign_or_traversal_ids_without_touching_save() {
        let root = test_dir("reject");
        let game = root.join("profile").join(TID);
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("userdata.dat"), b"LIVE").unwrap();
        for bad in ["../x", "OUTRO_backup_1", &format!("{TID}_backup_999"), &format!("{TID}_backup_/../x")] {
            assert_eq!(restore(&game, TID, bad).unwrap_err(), "Backup não encontrado", "{bad}");
        }
        assert_eq!(std::fs::read(game.join("userdata.dat")).unwrap(), b"LIVE");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn backup_without_files_is_none() {
        let root = test_dir("empty");
        let game = root.join("profile").join(TID);
        std::fs::create_dir_all(&game).unwrap();
        assert!(!backup(&game, TID).unwrap().is_some());
        let _ = std::fs::remove_dir_all(&root);
    }
}
