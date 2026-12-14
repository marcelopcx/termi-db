use crate::tipos::ScriptSql;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn cargar_scripts(raiz: &Path) -> Vec<ScriptSql> {
    let mut out = Vec::new();
    if !raiz.exists() {
        return out;
    }
    recorrer(raiz, raiz, &mut out);
    out.sort_by(|a, b| {
        a.carpeta
            .to_lowercase()
            .cmp(&b.carpeta.to_lowercase())
            .then_with(|| a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase()))
    });
    out
}

fn recorrer(raiz: &Path, actual: &Path, out: &mut Vec<ScriptSql>) {
    let Ok(entries) = fs::read_dir(actual) else {
        return;
    };
    let mut rutas: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    rutas.sort();
    for p in rutas {
        let nom = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if nom.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            recorrer(raiz, &p, out);
        } else if p
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("sql"))
            .unwrap_or(false)
        {
            let rel_parent = p
                .parent()
                .and_then(|d| d.strip_prefix(raiz).ok())
                .and_then(|r| r.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("General")
                .to_string();
            let nombre = p
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "consulta.sql".into());
            let contenido = fs::read_to_string(&p).unwrap_or_default();
            out.push(ScriptSql {
                nombre,
                carpeta: rel_parent,
                ruta: p,
                contenido,
            });
        }
    }
}

pub fn guardar_script(
    raiz: &Path,
    carpeta: &str,
    nombre: &str,
    contenido: &str,
) -> Result<ScriptSql, String> {
    let mut nom = nombre.trim().replace('/', "-");
    if nom.is_empty() {
        return Err("El nombre del archivo no puede estar vacío".into());
    }
    if !nom.to_lowercase().ends_with(".sql") {
        nom.push_str(".sql");
    }
    let carp = carpeta.trim().replace("..", "");
    let carp = if carp.is_empty() || carp == "General" {
        String::new()
    } else {
        carp
    };
    let dir = if carp.is_empty() {
        raiz.to_path_buf()
    } else {
        raiz.join(&carp)
    };
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ruta = dir.join(&nom);
    fs::write(&ruta, contenido).map_err(|e| e.to_string())?;
    Ok(ScriptSql {
        nombre: nom,
        carpeta: if carp.is_empty() { "General".into() } else { carp },
        ruta,
        contenido: contenido.to_string(),
    })
}

pub fn renombrar_script(script: &ScriptSql, nuevo_nombre: &str) -> Result<PathBuf, String> {
    let mut nom = nuevo_nombre.trim().replace('/', "-");
    if nom.is_empty() {
        return Err("Nombre vacío".into());
    }
    if !nom.to_lowercase().ends_with(".sql") {
        nom.push_str(".sql");
    }
    let parent = script
        .ruta
        .parent()
        .ok_or_else(|| "Ruta inválida".to_string())?;
    let destino = parent.join(&nom);
    fs::rename(&script.ruta, &destino).map_err(|e| e.to_string())?;
    Ok(destino)
}

pub fn eliminar_script_papelera(ruta: &Path) -> Result<(), String> {
    if !ruta.exists() {
        return Ok(());
    }
    if cfg!(target_os = "macos") {
        let ok = Command::new("/usr/bin/trash")
            .arg(ruta)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Ok(());
        }
    } else {
        let ok = Command::new("gio")
            .args(["trash"])
            .arg(ruta)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Ok(());
        }
    }
    fs::remove_file(ruta).map_err(|e| e.to_string())
}
