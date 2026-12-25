//! Atualização do app: lê o `latest.json` da release, baixa o pacote deste tipo de instalação,
//! confere a assinatura minisign e só então troca o app.

use crate::app::{app_dir, portable_dir, AppHandle, Dir};
use anyhow::{anyhow, bail, Context as _};
use semver::Version;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Chave pública do updater (a mesma configurada na v0.4.2).
const PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEY4Qjk4QjJEQTRDRTM2MjUKUldRbE5zNmtMWXU1K0FXeHpTTHpJSHhyRUxaUTBXdm5oaUxoa2huUlU3b0lMZmN4ZDdiSCtJT1UK";
const ENDPOINT: &str = "https://github.com/pendiego/Eden-Mod-Manager/releases/latest/download/latest.json";
const NO_UPDATE: &str = "Nenhuma atualização disponível";

pub(crate) struct UpdateInfo {
    pub(crate) current: String,
    /// Só quando a release é mais nova que o app.
    pub(crate) version: Option<String>,
    pub(crate) notes: Option<String>,
}

#[derive(Deserialize)]
struct Manifest {
    version: String,
    notes: Option<String>,
    platforms: HashMap<String, Asset>,
}

#[derive(Deserialize)]
struct Asset {
    url: String,
    signature: String,
}

struct Release {
    version: Version,
    notes: Option<String>,
    asset: Asset,
}

/// Como este app foi instalado; decide a chave do manifesto e o jeito de trocar.
enum Target {
    Portable,
    Nsis,
    AppImage(PathBuf),
    Deb,
    MacApp,
}

impl Target {
    fn current() -> Self {
        if cfg!(windows) {
            if portable_dir().is_some() { Self::Portable } else { Self::Nsis }
        } else if cfg!(target_os = "macos") {
            Self::MacApp
        } else {
            appimage().map_or(Self::Deb, Self::AppImage)
        }
    }

    /// Chaves do `latest.json`, da mais específica para a genérica.
    fn keys(&self) -> &'static [&'static str] {
        match self {
            Self::Portable => &["windows-x86_64-portable"],
            Self::Nsis => &["windows-x86_64-nsis", "windows-x86_64"],
            Self::AppImage(_) => &["linux-x86_64-appimage", "linux-x86_64"],
            Self::Deb => &["linux-x86_64-deb"],
            Self::MacApp => &["darwin-aarch64-app", "darwin-aarch64"],
        }
    }
}

/// Arquivo AppImage em execução. Um terminal que também é AppImage repassa `APPIMAGE` e `APPDIR`
/// aos filhos: se o nosso exe não está dentro de `APPDIR`, o arquivo é de outro app.
fn appimage() -> Option<PathBuf> {
    let file = PathBuf::from(std::env::var_os("APPIMAGE")?);
    if let Some(dir) = std::env::var_os("APPDIR") {
        let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
        if !exe.starts_with(Path::new(&dir).canonicalize().ok()?) {
            return None;
        }
    }
    Some(file)
}

/// Constante do updater, trocável por variável de ambiente só no exe de diagnóstico (`trace`).
fn setting(var: &str, default: &str) -> String {
    if cfg!(feature = "trace") {
        if let Ok(v) = std::env::var(var) {
            return v;
        }
    }
    default.into()
}

/// Versão do manifesto, se for maior que a atual.
fn newer(version: &str, current: &str) -> Result<Option<Version>, semver::Error> {
    let v = Version::parse(version.strip_prefix('v').unwrap_or(version))?;
    Ok((v > Version::parse(current)?).then_some(v))
}

async fn find(target: &Target) -> Result<Option<Release>, String> {
    let get = async {
        crate::catalog::HTTP_JSON
            .get(setting("EMM_UPDATE_ENDPOINT", ENDPOINT))
            .header("User-Agent", crate::catalog::UA)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await?
            .error_for_status()?
            .json::<Manifest>()
            .await
    };
    let fail = |e: &dyn std::fmt::Display| format!("Falha ao procurar atualização: {e}");
    let mut m = get.await.map_err(|e| fail(&e))?;
    let Some(version) = newer(&m.version, env!("CARGO_PKG_VERSION")).map_err(|e| fail(&e))? else { return Ok(None) };
    let asset = target.keys().iter().find_map(|k| m.platforms.remove(*k)).ok_or(NO_UPDATE)?;
    Ok(Some(Release { version, notes: m.notes, asset }))
}

pub(crate) async fn check_update(_app: AppHandle) -> Result<UpdateInfo, String> {
    let r = find(&Target::current()).await?;
    Ok(UpdateInfo {
        current: env!("CARGO_PKG_VERSION").into(),
        version: r.as_ref().map(|r| r.version.to_string()),
        notes: r.and_then(|r| r.notes),
    })
}

/// Baixa, confere e instala. Se der certo não volta: o processo sai e a versão nova abre.
pub(crate) async fn install_update(app: AppHandle) -> Result<(), String> {
    fn fail(e: impl std::fmt::Display) -> String {
        format!("Falha ao atualizar: {e}")
    }
    let target = Target::current();
    let Release { version, asset, .. } = find(&target).await?.ok_or(NO_UPDATE)?;
    let cache = app_dir(&app, Dir::Cache)?;
    let file = cache.join("update.bin");
    let downloaded = crate::install::download(&asset.url, &file, &app).await;
    crate::rt::spawn_blocking(move || {
        let bytes = downloaded.and_then(|_| std::fs::read(&file).map_err(|e| e.to_string()));
        let _ = std::fs::remove_file(&file);
        let bytes = bytes.map_err(fail)?;
        verify(&bytes, &asset.signature, &setting("EMM_UPDATE_PUBKEY", PUBKEY))?;
        // Daqui em diante só valem os bytes verificados, nunca o arquivo baixado.
        apply(&target, &version, &bytes, &cache).map_err(|e| fail(format!("{e:#}")))?;
        std::process::exit(0)
    })
    .await
    .map_err(fail)?
}

/// Troca o app e abre a versão nova (no NSIS, quem reabre é o instalador). Sem `cfg` por sistema:
/// assim todos os caminhos compilam em qualquer máquina.
fn apply(target: &Target, version: &Version, bytes: &[u8], cache: &Path) -> anyhow::Result<()> {
    match target {
        Target::Nsis => {
            let setup = std::env::temp_dir().join(format!("EdenModManager-{version}-setup.exe"));
            std::fs::write(&setup, bytes)?;
            // /P passivo, /R reabre o app, /NS não recria o atalho da área de trabalho
            Command::new(&setup).args(["/P", "/R", "/NS"]).spawn()?;
        }
        Target::Portable => {
            let exe = portable_exe(bytes)?;
            let cur = std::env::current_exe()?;
            swap(&cur, &cur.with_extension("exe.old"), || {
                std::fs::write(&cur, &exe)?;
                Command::new(&cur).spawn()?;
                Ok(())
            })?;
        }
        Target::AppImage(cur) => {
            replace_appimage(cur, bytes)?;
            Command::new(cur).spawn()?;
        }
        Target::Deb => {
            // antes do dpkg: depois da troca, /proc/self/exe aponta para o arquivo apagado
            let exe = std::env::current_exe()?;
            let deb = cache.join("update.deb");
            let done = std::fs::write(&deb, bytes)
                .map_err(Into::into)
                .and_then(|_| run(Command::new("pkexec").args(["dpkg", "-i"]).arg(&deb)));
            let _ = std::fs::remove_file(&deb);
            done?;
            Command::new(exe).spawn()?;
        }
        Target::MacApp => {
            let exe = std::env::current_exe()?;
            let cur = exe
                .ancestors()
                .find(|p| p.extension().is_some_and(|e| e == "app"))
                .ok_or_else(|| anyhow!("Arquivo não encontrado: .app"))?;
            // ao lado do app: mesmo volume, então a troca é só renomear
            let dir = cur.with_file_name(".eden-mod-manager-update");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir(&dir)?;
            let done = replace_mac_app(cur, &dir, bytes);
            let _ = std::fs::remove_dir_all(&dir);
            done?;
        }
    }
    Ok(())
}

fn portable_exe(zip: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut exe = Vec::new();
    zip::ZipArchive::new(std::io::Cursor::new(zip))?.by_name("EdenModManager.exe")?.read_to_end(&mut exe)?;
    Ok(exe)
}

/// Grava ao lado e renomeia por cima: o arquivo em uso nunca fica pela metade.
fn replace_appimage(cur: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let new = with_suffix(cur, ".new");
    let done = std::fs::write(&new, bytes)
        .and_then(|_| std::fs::set_permissions(&new, std::fs::metadata(cur)?.permissions()))
        .and_then(|_| std::fs::rename(&new, cur));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

fn replace_mac_app(cur: &Path, dir: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let tar = dir.join("update.tar.gz");
    std::fs::write(&tar, bytes)?;
    run(Command::new("/usr/bin/tar").arg("-xzf").arg(&tar).arg("-C").arg(dir))?;
    let new = std::fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .ok_or_else(|| anyhow!("Arquivo não encontrado: .app"))?;
    let old = with_suffix(cur, ".old");
    swap(cur, &old, || {
        std::fs::rename(&new, cur)?;
        run(Command::new("/usr/bin/open").arg("-n").arg(cur))
    })?;
    remove(&old);
    Ok(())
}

/// Tira `cur` do caminho (vira `old`) e roda `place`, que põe a versão nova no lugar e a abre.
/// Se `place` falhar, o app antigo volta.
fn swap(cur: &Path, old: &Path, place: impl FnOnce() -> anyhow::Result<()>) -> anyhow::Result<()> {
    remove(old);
    std::fs::rename(cur, old)?;
    place().inspect_err(|_| {
        remove(cur);
        let _ = std::fs::rename(old, cur);
    })
}

fn remove(p: &Path) {
    let _ = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) };
}

fn with_suffix(p: &Path, suffix: &str) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(suffix);
    s.into()
}

fn run(cmd: &mut Command) -> anyhow::Result<()> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let out = cmd.output().with_context(|| program.clone())?;
    if !out.status.success() {
        bail!("{program}: {} {}", out.status, String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

fn verify(data: &[u8], sig_b64: &str, pubkey_b64: &str) -> Result<(), String> {
    use base64::Engine;
    let bad = || "Assinatura da atualização inválida".to_string();
    let dec = |s: &str| {
        base64::engine::general_purpose::STANDARD
            .decode(s.trim())
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
    };
    let pk = minisign_verify::PublicKey::decode(&dec(pubkey_b64).ok_or_else(bad)?).map_err(|_| bad())?;
    let sig = minisign_verify::Signature::decode(&dec(sig_b64).ok_or_else(bad)?).map_err(|_| bad())?;
    pk.verify(data, &sig, true).map_err(|_| bad())
}

/// Remove o exe antigo deixado pela troca do portátil. O processo antigo pode ainda estar
/// fechando, então tenta de novo em uma thread.
pub fn cleanup_old_exe() {
    let Ok(old) = std::env::current_exe().map(|e| e.with_extension("exe.old")) else { return };
    if !old.exists() {
        return;
    }
    std::thread::spawn(move || {
        for _ in 0..20 {
            if std::fs::remove_file(&old).is_ok() || !old.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const PK: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEQ4M0I3MTU0N0FFMDcxRkQKUldUOWNlQjZWSEU3Mk03ZHNaeU8xMFRnRTBYN2ttRzlzT1VpQTZHL3VVd29RMy9LRmpCNkVSQnMK";
    const SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUOWNlQjZWSEU3MkRDT0RvSWNuZzRKNmtXZndxcGJlbUZnV2RwQlRPYkxicmRmYnp3SnpXSEp0S1ZET2xkMitQVXlUWEViZHF5STMwUnErNzZhZG9rVmZadWFTLy9LR0FVPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzkxNTAzNjA1CWZpbGU6ZGF0YS5iaW4KU2tVNWRDdVRGVXpDYmFSSGVCUG9XaXh4NjhyOW5OMklYc0lGVDdkWkxzb2dJZ1QvK1BSYnh4NEZpVVY1ek5scWVVMG9DZUVYbTFWcU01elZ5VE1LQnc9PQo=";

    #[test]
    fn verify_accepts_signed_and_rejects_tampered() {
        assert!(verify(b"eden-mod-manager", SIG, PK).is_ok());
        assert!(verify(b"eden-mod-manageR", SIG, PK).is_err());
        assert!(verify(b"eden-mod-manager", SIG, PUBKEY).is_err());
    }

    /// Confere no CI cada pacote assinado antes de publicar: `EMM_VERIFY=<arquivo>`, com `<arquivo>.sig` ao lado.
    #[test]
    #[ignore]
    fn verify_release_file() {
        let file = std::env::var("EMM_VERIFY").expect("EMM_VERIFY");
        let sig = std::fs::read_to_string(format!("{file}.sig")).expect("arquivo .sig");
        verify(&std::fs::read(&file).expect("arquivo"), &sig, PUBKEY).expect(&file);
    }

    #[test]
    fn newer_only_accepts_greater_versions() {
        let is_newer = |v| newer(v, "0.5.0").unwrap().is_some();
        assert_eq!(newer("v0.5.1", "0.5.0").unwrap().unwrap().to_string(), "0.5.1");
        assert!(is_newer("0.10.0"));
        assert!(is_newer("0.6.0-rc.1"));
        assert!(!is_newer("0.5.0"));
        assert!(!is_newer("v0.5.0"));
        assert!(!is_newer("0.4.9"));
        assert!(!is_newer("0.5.0-rc.1"));
        assert!(newer("../0.6.0", "0.5.0").is_err());
    }

    #[test]
    fn target_picks_specific_key_then_generic() {
        let pick = |t: Target, keys: &[&'static str]| t.keys().iter().copied().find(|k| keys.contains(k));
        let all = [
            "windows-x86_64",
            "windows-x86_64-nsis",
            "windows-x86_64-portable",
            "linux-x86_64",
            "linux-x86_64-appimage",
            "linux-x86_64-deb",
            "darwin-aarch64",
            "darwin-aarch64-app",
        ];
        assert_eq!(pick(Target::Portable, &all), Some("windows-x86_64-portable"));
        assert_eq!(pick(Target::Nsis, &all), Some("windows-x86_64-nsis"));
        assert_eq!(pick(Target::AppImage("a".into()), &all), Some("linux-x86_64-appimage"));
        assert_eq!(pick(Target::Deb, &all), Some("linux-x86_64-deb"));
        assert_eq!(pick(Target::MacApp, &all), Some("darwin-aarch64-app"));

        let generic = ["windows-x86_64", "linux-x86_64", "darwin-aarch64"];
        assert_eq!(pick(Target::Nsis, &generic), Some("windows-x86_64"));
        assert_eq!(pick(Target::AppImage("a".into()), &generic), Some("linux-x86_64"));
        assert_eq!(pick(Target::MacApp, &generic), Some("darwin-aarch64"));
        // o genérico é outro formato: portátil e deb nunca podem cair nele
        assert_eq!(pick(Target::Portable, &generic), None);
        assert_eq!(pick(Target::Deb, &generic), None);
    }

    #[test]
    fn failed_swap_restores_old_app() {
        let dir = std::env::temp_dir().join(format!("emm-update-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (cur, old) = (dir.join("app.exe"), dir.join("app.exe.old"));
        std::fs::write(&cur, "antigo").unwrap();
        std::fs::write(&old, "sobra").unwrap();

        let failed = swap(&cur, &old, || {
            std::fs::write(&cur, "nov")?;
            bail!("disco cheio")
        });
        assert!(failed.is_err());
        assert_eq!(std::fs::read_to_string(&cur).unwrap(), "antigo");
        assert!(!old.exists());

        swap(&cur, &old, || Ok(std::fs::write(&cur, "novo")?)).unwrap();
        assert_eq!(std::fs::read_to_string(&cur).unwrap(), "novo");
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "antigo");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn appimage_is_replaced_in_place() {
        let dir = std::env::temp_dir().join(format!("emm-update-appimage-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cur = dir.join("Eden.AppImage");
        std::fs::write(&cur, "antigo").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&cur, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        replace_appimage(&cur, b"novo").unwrap();
        assert_eq!(std::fs::read(&cur).unwrap(), b"novo");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(std::fs::metadata(&cur).unwrap().permissions().mode() & 0o777, 0o755);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
