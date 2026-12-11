//! Log simples em `minimap.log`, ao lado da DLL. Dentro do jogo não há console, então é
//! aqui que dá para ver quais ganchos foram instalados e como o jogo usa o mouse/controle.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static FILE: OnceLock<Mutex<std::fs::File>> = OnceLock::new();

/// Cria (ou recria) o arquivo de log. Chamado uma vez na inicialização.
pub fn init(path: PathBuf) {
    if let Ok(file) = std::fs::File::create(path) {
        let _ = FILE.set(Mutex::new(file));
    }
}

pub fn write(message: &str) {
    if let Some(file) = FILE.get() {
        if let Ok(mut file) = file.lock() {
            let _ = writeln!(file, "{message}");
            let _ = file.flush();
        }
    }
}

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => { $crate::log::write(&format!($($arg)*)) };
}
