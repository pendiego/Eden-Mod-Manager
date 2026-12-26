use crate::catalog::{self, Catalog};
use crate::emu::{self, Emu, Kind};
use crate::{gamebanana, install};
use futures::channel::mpsc::{unbounded, UnboundedReceiver, UnboundedSender};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

pub enum Event {
    Download { received: u64, total: Option<u64> },
    GbMore(gamebanana::GbMore),
    NszStage(&'static str),
    NszProgress { percent: Option<f64>, step: String },
    NszLog(String),
}

pub struct Inner {
    pub catalog: Mutex<Option<Catalog>>,
    pub pending: install::Pending,
    pub peek: install::PeekCache,
    tx: UnboundedSender<Event>,
}

#[derive(Clone)]
pub struct AppHandle(Arc<Inner>);

impl std::ops::Deref for AppHandle {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl AppHandle {
    pub fn new() -> (Self, UnboundedReceiver<Event>) {
        let (tx, rx) = unbounded();
        let inner = Inner {
            catalog: Mutex::new(None),
            pending: install::Pending::default(),
            peek: install::PeekCache::default(),
            tx,
        };
        (Self(Arc::new(inner)), rx)
    }

    pub fn emit(&self, e: Event) {
        let _ = self.0.tx.unbounded_send(e);
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Settings {
    emulator: Kind,
    /// pasta de dados escolhida por emulador
    dirs: HashMap<Kind, String>,
    /// executável escolhido por emulador (quando a detecção automática não acha)
    #[serde(default)]
    exes: HashMap<Kind, String>,
    /// arquivo do jogo escolhido pelo usuário, por TID (maiúsculo)
    #[serde(default)]
    game_files: HashMap<String, String>,
}

#[derive(Clone, Copy)]
pub enum Dir {
    Config,
    Data,
    Cache,
}

/// Pasta do executável quando o modo portátil está ativo (arquivo `portable` ao lado do exe).
pub(crate) fn portable_dir() -> Option<PathBuf> {
    let d = std::env::current_exe().ok()?.parent()?.to_path_buf();
    d.join("portable").exists().then_some(d)
}

/// Modo portátil: tudo (configurações, cache, ferramentas) fica em `data/` ao lado do exe,
/// sem tocar no perfil do usuário. Senão, as mesmas pastas do Tauri (`dev.edenmodhub.app`).
pub(crate) fn app_dir(_app: &AppHandle, kind: Dir) -> Result<PathBuf, String> {
    if let Some(d) = portable_dir() {
        return Ok(d.join("data").join(match kind {
            Dir::Config => "config",
            Dir::Data => "data",
            Dir::Cache => "cache",
        }));
    }
    let base = match kind {
        Dir::Config => dirs::config_dir(),
        Dir::Data => dirs::data_dir(),
        Dir::Cache => dirs::cache_dir(),
    }
    .ok_or("Pasta do app não encontrada")?;
    Ok(base.join("dev.edenmodhub.app"))
}

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app_dir(app, Dir::Config)?.join("settings.json"))
}

fn load_settings(app: &AppHandle) -> Settings {
    settings_path(app)
        .ok()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_settings(app: &AppHandle, s: &Settings) -> Result<(), String> {
    let sp = settings_path(app)?;
    std::fs::create_dir_all(sp.parent().unwrap()).map_err(|e| e.to_string())?;
    let json = serde_json::to_vec(s).map_err(|e| e.to_string())?;
    std::fs::write(sp, json).map_err(|e| e.to_string())
}

fn emu_for(s: &Settings, kind: Kind) -> Option<Emu> {
    let dir = s
        .dirs
        .get(&kind)
        .map(PathBuf::from)
        .filter(|p| kind.validate(p))
        .or_else(|| kind.default_dir())?;
    Some(Emu { kind, dir })
}

pub(crate) fn current_emu(app: &AppHandle) -> Option<Emu> {
    let s = load_settings(app);
    emu_for(&s, s.emulator)
}

pub(crate) fn resolve_emu(app: &AppHandle) -> Result<Emu, String> {
    current_emu(app).ok_or_else(|| "Pasta do emulador não configurada".to_string())
}

/// Bloqueia enquanto lista os processos do sistema.
pub(crate) fn emu_running(app: &AppHandle) -> Result<bool, String> {
    let emu = resolve_emu(app)?;
    let exe = resolved_exe(&load_settings(app), &emu);
    Ok(emu.is_running(exe.as_deref()))
}

/// `Err(msg)` com o emulador aberto: ele regrava a configuração ao sair.
pub(crate) async fn ensure_closed(app: &AppHandle, msg: &str) -> Result<(), String> {
    let app = app.clone();
    let running = crate::rt::spawn_blocking(move || emu_running(&app)).await.map_err(|e| e.to_string())??;
    if running { Err(msg.into()) } else { Ok(()) }
}

pub(crate) struct EmuInfo {
    pub(crate) kind: Kind,
    pub(crate) dir: Option<String>,
}

pub(crate) fn get_emu(app: AppHandle) -> EmuInfo {
    EmuInfo {
        kind: load_settings(&app).emulator,
        dir: current_emu(&app).map(|e| e.dir.to_string_lossy().into_owned()),
    }
}

pub(crate) fn set_emulator(app: AppHandle, kind: Kind) -> Result<(), String> {
    let mut s = load_settings(&app);
    s.emulator = kind;
    save_settings(&app, &s)
}

pub(crate) fn set_emu_dir(app: AppHandle, kind: Kind, path: String) -> Result<(), String> {
    let mut s = load_settings(&app);
    if !kind.validate(std::path::Path::new(&path)) {
        return Err(kind.invalid_msg().into());
    }
    s.dirs.insert(kind, path);
    save_settings(&app, &s)
}

fn resolved_exe(s: &Settings, emu: &Emu) -> Option<std::path::PathBuf> {
    s.exes.get(&emu.kind).map(std::path::PathBuf::from).filter(|p| p.is_file()).or_else(|| emu::find_exe(emu))
}

/// Executável do emulador ativo (salvo ou detectado); `None` quando o app precisa pedir ao usuário.
pub(crate) fn emu_exe(app: AppHandle) -> Option<String> {
    let s = load_settings(&app);
    resolved_exe(&s, &emu_for(&s, s.emulator)?).map(|p| p.to_string_lossy().into_owned())
}

pub(crate) fn set_emu_exe(app: AppHandle, path: String) -> Result<(), String> {
    if !std::path::Path::new(&path).is_file() {
        return Err("Executável do emulador inválido".into());
    }
    let mut s = load_settings(&app);
    s.exes.insert(s.emulator, path);
    save_settings(&app, &s)
}

/// Arquivo do jogo escolhido pelo usuário, para jogos cujo nome não traz o TID (o app não lê o TID de dentro do nsp/xci: precisa de prod.keys).
pub(crate) fn set_game_file(app: AppHandle, tid: String, path: String) -> Result<(), String> {
    emu::check_tid(&tid)?;
    let p = std::path::Path::new(&path);
    if !p.is_file() || !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("nsp") || x.eq_ignore_ascii_case("xci")) {
        return Err("Arquivo do jogo inválido".into());
    }
    let mut s = load_settings(&app);
    s.game_files.insert(tid.to_ascii_uppercase(), path);
    save_settings(&app, &s)
}

/// Abre o jogo no emulador ativo (`-g <arquivo>` no Eden/yuzu; o arquivo como argumento no Ryujinx).
pub(crate) fn launch_game(app: AppHandle, tid: String) -> Result<(), String> {
    emu::check_tid(&tid)?;
    let s = load_settings(&app);
    let emu = emu_for(&s, s.emulator).ok_or("Pasta do emulador não configurada")?;
    let exe = resolved_exe(&s, &emu).ok_or("Executável do emulador não encontrado")?;
    let saved = s.game_files.get(&tid.to_ascii_uppercase()).map(std::path::PathBuf::from).filter(|p| p.is_file());
    let game = match saved { Some(p) => p, None => emu::game_file(&emu, &tid)? };
    let mut cmd = std::process::Command::new(&exe);
    if emu.kind != Kind::Ryujinx { cmd.arg("-g"); }
    // stdio nulo: o app não tem console e herdar handles inválidos faz o CreateProcess falhar (os error 50)
    cmd.arg(&game).current_dir(exe.parent().unwrap_or(std::path::Path::new(".")))
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    let mut child = cmd.spawn().map_err(|e| format!("Falha ao iniciar o emulador: {e}"))?;
    std::thread::spawn(move || { let _ = child.wait(); }); // colhe o processo; o emulador segue vivo se o app fechar
    Ok(())
}

pub(crate) struct EmuDir {
    pub(crate) kind: Kind,
    pub(crate) dir: Option<String>,
}

pub(crate) fn get_emu_dirs(app: AppHandle) -> Vec<EmuDir> {
    let s = load_settings(&app);
    [Kind::Eden, Kind::Yuzu, Kind::Ryujinx]
        .map(|kind| EmuDir { kind, dir: emu_for(&s, kind).map(|e| e.dir.to_string_lossy().into_owned()) })
        .into()
}

pub(crate) async fn get_catalog(app: AppHandle, force: bool) -> Result<Catalog, String> {
    let cache = app_dir(&app, Dir::Cache)?.join("catalog.json");
    let cached = catalog::load_cached(&cache);
    if !force {
        if let Some(c) = cached
            .as_ref()
            .filter(|c| c.schema == catalog::SCHEMA && catalog::now_secs().saturating_sub(c.fetched_at) < 86400)
        {
            *app.catalog.lock() = Some(c.clone());
            return Ok(c.clone());
        }
    }
    let cat = match catalog::fetch_catalog(&cache).await {
        Ok(c) => c,
        Err(e) => cached.ok_or(e)?,
    };
    *app.catalog.lock() = Some(cat.clone());
    Ok(cat)
}

/// Mods do GameBanana para um jogo; entram no catálogo em memória (substituindo os anteriores do jogo)
/// para que `prepare_install` os encontre.
pub(crate) async fn gamebanana_mods(app: AppHandle, tid: String, name: String, all: bool, fresh: bool, request_id: u64) -> Result<gamebanana::GbList, String> {
    emu::check_tid(&tid)?;
    // só o pedido mais recente grava no catálogo: um modo antigo e lento não sobrescreve o novo
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let list = gamebanana::list_for_request(Some(&app), &tid, &name, all, fresh, request_id).await?;
    if SEQ.load(std::sync::atomic::Ordering::SeqCst) == n {
        if let Some(c) = app.catalog.lock().as_mut() {
            c.mods.retain(|m| m.source != catalog::Source::Gamebanana || m.tid.as_deref() != Some(&tid));
            c.mods.extend(list.mods.iter().map(|m| m.entry.clone()));
        }
    }
    Ok(list)
}

pub(crate) struct PrefetchGame {
    pub(crate) tid: String,
    pub(crate) name: Option<String>,
}

pub(crate) fn prefetch_gamebanana(games: Vec<PrefetchGame>) {
    crate::rt::spawn(async move {
        let pairs: Vec<(String, String)> = games
            .into_iter()
            .filter_map(|g| g.name.map(|n| (g.tid, n)))
            .collect();
        gamebanana::prefetch_curated(pairs).await;
    });
}

pub(crate) fn list_games(app: AppHandle) -> Result<Vec<emu::Game>, String> {
    let emu = resolve_emu(&app)?;
    let names = app.catalog.lock().as_ref().map(|c| c.names.clone()).unwrap_or_default();
    Ok(emu::list_games(&emu, &names))
}

pub(crate) fn count_games(app: AppHandle, kind: Kind) -> usize {
    let s = load_settings(&app);
    emu_for(&s, kind).map_or(0, |e| emu::count_games(&e))
}

/// Capa de um jogo pela internet (api.nlib.cc), reduzida a 128px (JPEG cru) e guardada no cache do app.
/// Falhas viram `None`: capa é enfeite, não deve gerar aviso de erro.
pub(crate) async fn game_cover(app: AppHandle, tid: String) -> Option<Vec<u8>> {
    if tid.len() != 16 || !tid.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let file = app_dir(&app, Dir::Cache).ok()?.join("covers").join(format!("{}.jpg", tid.to_lowercase()));
    let bytes = match std::fs::read(&file) {
        Ok(b) => b,
        Err(_) => {
            let resp = reqwest::Client::new()
                .get(format!("https://api.nlib.cc/nx/{tid}/icon"))
                .header("User-Agent", catalog::UA)
                .timeout(std::time::Duration::from_secs(20))
                .send()
                .await
                .ok()?
                .error_for_status()
                .ok()?;
            let raw = resp.bytes().await.ok()?;
            let small = image::load_from_memory(&raw).ok()?.thumbnail(128, 128);
            let mut out = Vec::new();
            small.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Jpeg).ok()?;
            let _ = std::fs::create_dir_all(file.parent()?);
            let _ = std::fs::write(&file, &out);
            out
        }
    };
    Some(bytes)
}

pub(crate) fn open_mod_folder(app: AppHandle, tid: String) -> Result<PathBuf, String> {
    emu::check_tid(&tid)?;
    let dir = install::mod_folder(&app, &tid)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}
