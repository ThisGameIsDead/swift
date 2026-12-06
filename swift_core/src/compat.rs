// Kompat-Shim: stellt die wenigen Framework-Typen bereit, die der Rust-Code
// aus einer früheren Tauri-Umgebung erwartet (AppHandle / Manager / Emitter /
// State / RunEvent / async_runtime). Swift spricht die Rust-Lib über die
// C-ABI in lib.rs an; eine echte Runtime gibt es hier nicht.

use std::future::Future;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

static APP_DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
static LOGS_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_app_data_dir(p: PathBuf) {
    let _ = APP_DATA_DIR.set(p);
}
pub fn set_logs_dir(p: PathBuf) {
    let _ = LOGS_DIR.set(p);
}
pub fn app_data_dir() -> PathBuf {
    APP_DATA_DIR
        .get()
        .cloned()
        .unwrap_or_else(default_app_data_dir)
}
pub fn logs_dir() -> PathBuf {
    LOGS_DIR.get().cloned().unwrap_or_else(|| app_data_dir().join("logs"))
}

fn default_app_data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("Swift");
        }
    }
    std::env::temp_dir().join("Swift")
}

#[derive(Clone, Default)]
pub struct AppHandle {
    inner: Arc<AppHandleInner>,
}

#[derive(Default)]
struct AppHandleInner;

impl AppHandle {
    pub fn new() -> Self {
        Self { inner: Arc::new(AppHandleInner) }
    }
    pub fn path(&self) -> PathResolver {
        PathResolver
    }
    pub fn emit<P: serde::Serialize>(&self, _event: &str, _payload: P) -> Result<(), String> {
        Ok(())
    }
}

pub struct PathResolver;
impl PathResolver {
    pub fn app_data_dir(&self) -> Result<PathBuf, String> {
        Ok(app_data_dir())
    }
    pub fn app_config_dir(&self) -> Result<PathBuf, String> {
        Ok(app_data_dir())
    }
    pub fn app_log_dir(&self) -> Result<PathBuf, String> {
        Ok(logs_dir())
    }
    pub fn app_cache_dir(&self) -> Result<PathBuf, String> {
        Ok(app_data_dir().join("cache"))
    }
    pub fn resource_dir(&self) -> Result<PathBuf, String> {
        Ok(app_data_dir().join("resources"))
    }
    pub fn download_dir(&self) -> Result<PathBuf, String> {
        #[cfg(windows)]
        {
            if let Ok(up) = std::env::var("USERPROFILE") {
                return Ok(PathBuf::from(up).join("Downloads"));
            }
        }
        Ok(app_data_dir().join("downloads"))
    }
    pub fn home_dir(&self) -> Result<PathBuf, String> {
        #[cfg(windows)]
        {
            if let Ok(up) = std::env::var("USERPROFILE") {
                return Ok(PathBuf::from(up));
            }
        }
        if let Ok(h) = std::env::var("HOME") {
            return Ok(PathBuf::from(h));
        }
        Ok(app_data_dir())
    }
    pub fn resolve(&self, p: impl Into<PathBuf>, _base: BaseDirectory) -> Result<PathBuf, String> {
        Ok(p.into())
    }
}

pub enum BaseDirectory {
    AppData,
    AppLog,
    Resource,
}

pub trait Manager {
    fn path(&self) -> PathResolver {
        PathResolver
    }
}
impl Manager for AppHandle {}

pub trait Emitter {
    fn emit<P: serde::Serialize>(&self, event: &str, payload: P) -> Result<(), String>;
}
impl Emitter for AppHandle {
    fn emit<P: serde::Serialize>(&self, event: &str, payload: P) -> Result<(), String> {
        AppHandle::emit(self, event, payload)
    }
}

#[derive(Debug, Clone)]
pub enum RunEvent {
    Exit,
    ExitRequested,
    Ready,
    Reopen,
    WindowEvent,
    Other,
}

pub struct State<'a, T>(pub &'a T);
impl<'a, T> State<'a, T> {
    pub fn inner(&self) -> &'a T {
        self.0
    }
}
impl<'a, T> Deref for State<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

pub mod async_runtime {
    use super::*;
    use tokio::runtime::{Handle, Runtime};

    static RUNTIME: OnceLock<Runtime> = OnceLock::new();

    fn runtime() -> &'static Runtime {
        RUNTIME.get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime")
        })
    }

    pub fn handle() -> Handle {
        if let Ok(h) = Handle::try_current() {
            h
        } else {
            runtime().handle().clone()
        }
    }

    pub fn spawn<F>(fut: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        handle().spawn(fut)
    }

    pub fn spawn_blocking<F, R>(f: F) -> tokio::task::JoinHandle<R>
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        handle().spawn_blocking(f)
    }

    pub fn block_on<F: Future>(fut: F) -> F::Output {
        match Handle::try_current() {
            Ok(_) => tokio::task::block_in_place(|| runtime().block_on(fut)),
            Err(_) => runtime().block_on(fut),
        }
    }
}
