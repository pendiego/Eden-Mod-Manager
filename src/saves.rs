use crate::install::{checked_path, copy_dir_all, unique_folder, TMP_PREFIX};
use crate::prefs::size;
use std::path::{Path, PathBuf};
use crate::app::{ensure_closed, resolve_emu, AppHandle};
use walkdir::WalkDir;

/// Acima disso o app oferece apagar os mais antigos; nunca apaga sozinho.
pub(crate) const KEEP: usize = 10;

#[derive(Debug, PartialEq)]
pub(crate) struct SaveBackup {
    pub(crate) id: String,
    pub(crate) created_at: u64,
    pub(crate) bytes: u64,
}

pub(crate) fn backup_prefix(tid: &str) -> String {
    format!("{}_backup_", tid.to_ascii_uppercase())
}

fn created_at(id: &str, tid: &str) -> Option<u64> {
    id.strip_prefix(&backup_prefix(tid))?.split(' ').next()?.parse().ok()
}

fn backup_path(parent: &Path, tid: &str, id: &str) -> Result<PathBuf, String> {
    created_at(id, tid)
        .filter(|_| !id.contains(['/', '\\']))
        .and_then(|_| checked_path(parent, id).ok())
        .ok_or_else(|| "Backup não encontrado".into())
}

/// O Windows recusa renomear uma pasta com arquivo aberto dentro; antivírus e sincronizadores os
/// seguram por instantes, então vale insistir por um segundo.
fn rename_dir(from: &Path, to: &Path) -> Result<(), String> {
    const ACCESS_DENIED: i32 = 5;
    const SHARING_VIOLATION: i32 = 32;
    let mut tries = 0;
    loop {
        let Err(e) = std::fs::rename(from, to) else { return Ok(()) };
        if !cfg!(windows) || !matches!(e.raw_os_error(), Some(ACCESS_DENIED | SHARING_VIOLATION)) {
            return Err(e.to_string());
        }
        if tries == 10 {
            return Err("outro programa está usando a pasta do save. Feche-o e tente de novo.".into());
        }
        tries += 1;
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn has_files(dir: &Path) -> Result<bool, String> {
    match std::fs::metadata(dir) {
        Ok(m) if m.is_dir() => {}
        Ok(_) => return Err("Falha ao ler pasta de saves: o caminho não é uma pasta".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(format!("Falha ao ler pasta de saves: {e}")),
    }
    for entry in WalkDir::new(dir) {
        let entry = entry.map_err(|e| format!("Falha ao ler pasta de saves: {e}"))?;
        if entry.file_type().is_file() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn backup_with(
    game_dir: &Path,
    tid: &str,
    copy: impl FnOnce(&Path, &Path) -> Result<(), String>,
) -> Result<Option<PathBuf>, String> {
    if !has_files(game_dir)? {
        return Ok(None);
    }
    let parent = game_dir.parent().ok_or("Pasta pai de save inválida")?;
    let now = crate::catalog::now_secs();
    let dir = parent.join(unique_folder(parent, &format!("{}{}", backup_prefix(tid), now)));
    let stage = parent.join(unique_folder(parent, &format!("{TMP_PREFIX}backup-{tid}-{now}")));
    let published = copy(game_dir, &stage).and_then(|_| rename_dir(&stage, &dir));
    if let Err(e) = published {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("Falha ao criar backup do save: {e}"));
    }
    Ok(Some(dir))
}

pub(crate) fn backup(game_dir: &Path, tid: &str) -> Result<Option<PathBuf>, String> {
    backup_with(game_dir, tid, |src, dst| copy_dir_all(src, dst).map_err(|e| e.to_string()))
}

pub(crate) fn list(parent: &Path, tid: &str) -> Vec<SaveBackup> {
    let mut out: Vec<SaveBackup> = std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            let created_at = created_at(&id, tid)?;
            Some(SaveBackup { bytes: size(&e.path()), id, created_at })
        })
        .collect();
    out.sort_by(|a, b| (b.created_at, &b.id).cmp(&(a.created_at, &a.id)));
    out
}

pub(crate) fn restore(game_dir: &Path, tid: &str, id: &str) -> Result<(), String> {
    let parent = game_dir.parent().ok_or("Pasta pai de save inválida")?;
    let backup_dir = backup_path(parent, tid, id)?;
    if !backup_dir.is_dir() {
        return Err("Backup não encontrado".into());
    }

    let live = match std::fs::symlink_metadata(game_dir) {
        Ok(m) if m.is_dir() => true,
        Ok(_) => return Err("Falha ao restaurar save: o save atual não é uma pasta".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => return Err(format!("Falha ao restaurar save: {e}")),
    };
    let keep = if live { has_files(game_dir)? } else { false };

    let stage = checked_path(parent, &format!("{TMP_PREFIX}restore-{tid}"))?;
    let _ = std::fs::remove_dir_all(&stage);
    if let Err(e) = copy_dir_all(&backup_dir, &stage) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("Falha ao restaurar save: {e}"));
    }

    let mut previous = None;
    if live {
        let name = format!("{}{}", backup_prefix(tid), crate::catalog::now_secs());
        let aside = parent.join(unique_folder(parent, &name));
        if let Err(e) = rename_dir(game_dir, &aside) {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(format!("Falha ao restaurar save: {e}"));
        }
        previous = Some((aside, keep));
    }
    if let Err(e) = rename_dir(&stage, game_dir) {
        if let Some((aside, _)) = &previous {
            let _ = rename_dir(aside, game_dir);
        }
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("Falha ao restaurar save: {e}"));
    }
    if let Some((aside, false)) = previous {
        let _ = std::fs::remove_dir_all(aside);
    }
    Ok(())
}

/// Tira o nome de backup antes de apagar: uma falha no meio não deixa um backup incompleto na lista.
fn delete(parent: &Path, tid: &str, ids: &[String]) -> Result<(), String> {
    for id in ids {
        let dir = backup_path(parent, tid, id)?;
        if !dir.exists() {
            continue;
        }
        let trash = parent.join(unique_folder(parent, &format!("{TMP_PREFIX}delete-{id}")));
        rename_dir(&dir, &trash)
            .and_then(|_| std::fs::remove_dir_all(&trash).map_err(|e| e.to_string()))
            .map_err(|e| format!("Falha ao remover backup: {e}"))?;
    }
    Ok(())
}

const CLOSE_FIRST: &str = "Feche o emulador antes de fazer backup ou restaurar um save.";

fn save_dir(app: &AppHandle, tid: &str) -> Result<PathBuf, String> {
    resolve_emu(app)?.save_dir(tid)
}

pub(crate) fn save_parent(app: AppHandle, tid: String) -> Result<PathBuf, String> {
    Ok(save_dir(&app, &tid)?.parent().ok_or("Pasta pai de save inválida")?.to_path_buf())
}

pub(crate) fn list_backups(app: AppHandle, tid: String) -> Result<Vec<SaveBackup>, String> {
    Ok(list(&save_parent(app, tid.clone())?, &tid))
}

pub(crate) async fn backup_save(app: AppHandle, tid: String) -> Result<(), String> {
    ensure_closed(&app, CLOSE_FIRST).await?;
    crate::rt::spawn_blocking(move || match backup(&save_dir(&app, &tid)?, &tid)? {
        Some(_) => Ok(()),
        None => Err("Nenhum save encontrado para este jogo".into()),
    })
    .await
    .map_err(|e| e.to_string())?
}

pub(crate) async fn restore_save(app: AppHandle, tid: String, id: String) -> Result<(), String> {
    ensure_closed(&app, CLOSE_FIRST).await?;
    crate::rt::spawn_blocking(move || restore(&save_dir(&app, &tid)?, &tid, &id)).await.map_err(|e| e.to_string())?
}

pub(crate) async fn delete_backups(app: AppHandle, tid: String, ids: Vec<String>) -> Result<(), String> {
    crate::rt::spawn_blocking(move || delete(&save_parent(app, tid.clone())?, &tid, &ids)).await.map_err(|e| e.to_string())?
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
        assert!(backup(&game, TID).unwrap().is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn failed_backup_copy_is_not_published_and_keeps_original() {
        let root = test_dir("backup-fail");
        let game = root.join("profile").join(TID);
        let parent = game.parent().unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("userdata.dat"), b"ORIGINAL").unwrap();

        let err = backup_with(&game, TID, |_, dst| {
            std::fs::create_dir_all(dst).unwrap();
            std::fs::write(dst.join("half.bin"), b"half").unwrap();
            Err("disco cheio".into())
        })
        .unwrap_err();
        assert!(err.starts_with("Falha ao criar backup do save: "), "{err}");
        assert!(list(parent, TID).is_empty());
        let leftovers: Vec<_> = std::fs::read_dir(parent)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(TMP_PREFIX))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        assert_eq!(std::fs::read(game.join("userdata.dat")).unwrap(), b"ORIGINAL");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn restore_keeps_live_path_when_it_is_not_a_readable_save_folder() {
        let root = test_dir("restore-live-file");
        let game = root.join("profile").join(TID);
        let parent = game.parent().unwrap();
        std::fs::create_dir_all(parent).unwrap();
        std::fs::write(&game, b"LIVE_NOT_A_DIR").unwrap();
        let backup_dir = parent.join(format!("{TID}_backup_1"));
        std::fs::create_dir_all(&backup_dir).unwrap();
        std::fs::write(backup_dir.join("userdata.dat"), b"BACKUP").unwrap();

        assert!(has_files(&game).unwrap_err().starts_with("Falha ao ler pasta de saves: "));
        let err = restore(&game, TID, &format!("{TID}_backup_1")).unwrap_err();
        assert!(err.starts_with("Falha ao restaurar save: "), "{err}");
        assert_eq!(std::fs::read(&game).unwrap(), b"LIVE_NOT_A_DIR");
        assert_eq!(std::fs::read(backup_dir.join("userdata.dat")).unwrap(), b"BACKUP");
        let leftovers: Vec<_> = std::fs::read_dir(parent)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(TMP_PREFIX))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn delete_removes_only_the_given_backups_of_this_game() {
        let root = test_dir("delete");
        for name in [TID.into(), format!("{TID}_backup_1"), format!("{TID}_backup_2"), "OUTRO_backup_1".into()] {
            std::fs::create_dir_all(root.join(&name)).unwrap();
            std::fs::write(root.join(&name).join("a"), b"a").unwrap();
        }
        for bad in [TID, "OUTRO_backup_1", &format!("{TID}_backup_2/a"), "../x"] {
            assert_eq!(delete(&root, TID, &[bad.to_string()]).unwrap_err(), "Backup não encontrado", "{bad}");
        }
        delete(&root, TID, &[format!("{TID}_backup_1")]).unwrap();
        delete(&root, TID, &[format!("{TID}_backup_1")]).unwrap();
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 3);
        assert!(!root.join(format!("{TID}_backup_1")).exists());
        assert!(root.join(TID).exists() && root.join(format!("{TID}_backup_2")).exists() && root.join("OUTRO_backup_1").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Um arquivo aberto por outro programa impede o Windows de renomear a pasta do save.
    #[cfg(windows)]
    #[test]
    fn restore_waits_for_a_busy_file_and_keeps_the_save_when_it_stays_busy() {
        let root = test_dir("busy");
        let game = root.join("profile").join(TID);
        let parent = game.parent().unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("userdata.dat"), b"OLD").unwrap();
        backup(&game, TID).unwrap().unwrap();
        std::fs::write(game.join("userdata.dat"), b"NEW").unwrap();
        let id = list(parent, TID)[0].id.clone();

        let held = std::fs::File::open(game.join("userdata.dat")).unwrap();
        let err = restore(&game, TID, &id).unwrap_err();
        assert!(err.contains("outro programa está usando"), "{err}");
        assert_eq!(std::fs::read(game.join("userdata.dat")).unwrap(), b"NEW");
        assert_eq!(list(parent, TID).len(), 1);

        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            drop(held);
        });
        restore(&game, TID, &id).unwrap();
        release.join().unwrap();
        assert_eq!(std::fs::read(game.join("userdata.dat")).unwrap(), b"OLD");
        let _ = std::fs::remove_dir_all(&root);
    }
}
