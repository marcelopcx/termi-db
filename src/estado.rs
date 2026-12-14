use crate::tipos::{config_dir, ConexionCfg, RegistroQuery, Tema};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

pub fn cargar_historial() -> Vec<RegistroQuery> {
    let ruta = config_dir().join("history.json");
    fs::read_to_string(ruta)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn guardar_historial(lista: &[RegistroQuery]) {
    let dir = config_dir();
    let _ = fs::create_dir_all(&dir);
    let ruta = dir.join("history.json");
    if let Ok(json) = serde_json::to_string_pretty(lista) {
        let _ = fs::write(ruta, json);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigApp {
    pub tema: Tema,
    #[serde(default)]
    pub conexiones: Vec<ConexionCfg>,
    #[serde(default)]
    pub conexion_activa: usize,
    #[serde(default = "default_true")]
    pub solo_lectura_defecto: bool,
    #[serde(default = "default_true")]
    pub mostrar_sidebar: bool,
}

fn default_true() -> bool {
    true
}

impl Default for ConfigApp {
    fn default() -> Self {
        Self {
            tema: Tema::DbDark,
            conexiones: Vec::new(),
            conexion_activa: 0,
            solo_lectura_defecto: true,
            mostrar_sidebar: true,
        }
    }
}

impl ConfigApp {
    pub fn cargar() -> Self {
        let ruta = config_dir().join("config.json");
        if let Ok(txt) = fs::read_to_string(&ruta) {
            if let Ok(cfg) = serde_json::from_str::<ConfigApp>(&txt) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn guardar(&self) {
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);
        let ruta = dir.join("config.json");
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(ruta, json);
        }
    }
}

pub fn copiar_al_portapapeles(texto: &str) -> Result<(), String> {
    let programas: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
        &[("pbcopy", &[])]
    } else {
        &[
            ("wl-copy", &[]),
            ("xclip", &["-selection", "clipboard"]),
            ("xsel", &["--clipboard", "--input"]),
        ]
    };

    for (prog, args) in programas {
        if let Ok(mut child) = Command::new(prog)
            .args(*args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(texto.as_bytes());
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return Ok(());
            }
        }
    }
    Err("No se encontró utilidad de portapapeles".into())
}
