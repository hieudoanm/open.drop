use std::path::PathBuf;

use open_drop_core::{
    ServerHandle, TransferLogger, configured_log_path, default_share_dir, generate_token,
};
use rune::{AppHandle, Pixels, TextEdit};

pub struct State {
    pub server: Option<ServerHandle>,
    pub handle: Option<AppHandle<State>>,
    pub logger: Option<TransferLogger>,
    pub log_path: String,
    pub folder: TextEdit,
    pub port: TextEdit,
    pub token: TextEdit,
    pub url: String,
    pub qr: Pixels,
    pub notice: String,
    pub error: String,
    pub readonly: bool,
    pub drop_hover: bool,
    pub importing: usize,
    pub import_summary: String,
    pub theme: ThemeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    pub fn new() -> Self {
        let folder = std::env::var("OPEN_DROP_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| default_share_dir());
        Self {
            server: None,
            handle: None,
            logger: None,
            log_path: configured_log_path().display().to_string(),
            folder: TextEdit::new(folder.display().to_string()),
            port: TextEdit::new(std::env::var("OPEN_DROP_PORT").unwrap_or_else(|_| "8734".into())),
            token: TextEdit::new(
                std::env::var("OPEN_DROP_TOKEN").unwrap_or_else(|_| generate_token()),
            ),
            url: String::new(),
            qr: Pixels::new(),
            notice: "Choose a folder, then start sharing.".into(),
            error: String::new(),
            readonly: false,
            drop_hover: false,
            importing: 0,
            import_summary: String::new(),
            theme: ThemeMode::from_env(),
        }
    }

    pub fn with_handle(mut self, handle: AppHandle<State>) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn with_logger(mut self, logger: TransferLogger) -> Self {
        self.log_path = logger.path().display().to_string();
        self.logger = Some(logger);
        self
    }

    pub fn running(&self) -> bool {
        self.server.is_some()
    }
}
