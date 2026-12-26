//! Instrumentação de diagnóstico (marcas de abertura e log em stderr), só com `--features trace`.
//! Sem a feature, `mark` vira função vazia.

#[cfg(feature = "trace")]
static MARKS: parking_lot::Mutex<Vec<(&'static str, u128)>> = parking_lot::Mutex::new(Vec::new());

#[cfg(feature = "trace")]
pub(crate) fn mark(name: &'static str) {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    MARKS.lock().push((name, ms));
}

#[cfg(not(feature = "trace"))]
#[inline]
pub(crate) fn mark(_name: &'static str) {}

#[cfg(feature = "trace")]
pub(crate) fn flush_marks(path: &std::path::Path) {
    use std::io::Write as _;
    let out: String = MARKS.lock().iter().map(|(name, ms)| format!("{name} {ms}\n")).collect();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(out.as_bytes());
    }
}

#[cfg(feature = "trace")]
struct Stderr;

#[cfg(feature = "trace")]
impl log::Log for Stderr {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            eprintln!("[{} {}] {}", r.level(), r.target(), r.args());
        }
    }
    fn flush(&self) {}
}

/// Instala o logger em stderr quando `SPIKE_LOG` está no ambiente.
#[cfg(feature = "trace")]
pub(crate) fn init() {
    if std::env::var_os("SPIKE_LOG").is_some() && log::set_logger(&Stderr).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

#[cfg(not(feature = "trace"))]
pub(crate) fn init() {}
