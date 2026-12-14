mod app;
mod estado;
mod motor;
mod scripts;
mod tipos;
mod ui;

use crate::app::App;
use crate::tipos::{scripts_dir_defecto, ConexionCfg, MotorDb};
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::Terminal;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut es_demo = false;
    let mut solo_lectura_cli: Option<bool> = None;
    let mut conexion_cli: Option<ConexionCfg> = None;
    let mut scripts_dir: Option<PathBuf> = None;
    let mut script_inicial: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!(
                    "termi-db {} — Cliente de bases de datos SQL para la terminal estilo DBeaver\n\n\
                     Uso:\n  \
                     termi-db                                Abre tus conexiones guardadas\n  \
                     termi-db <archivo.sqlite>               Abre una base SQLite directamente\n  \
                     termi-db postgres://user:pass@host/db   Conecta directo a PostgreSQL\n  \
                     termi-db mysql://user:pass@host/db      Conecta directo a MySQL / MariaDB\n  \
                     termi-db --scripts <carpeta>            Carpeta de scripts .sql (defecto: ~/sql)\n  \
                     termi-db <consulta.sql>                 Abre ese archivo .sql en el editor\n  \
                     termi-db --read-only                    Arranca en modo solo lectura\n  \
                     termi-db --write                        Permite escrituras al iniciar\n  \
                     termi-db --demo                         Base SQLite interactiva de ejemplo",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            "-v" | "--version" => {
                println!("termi-db {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--demo" => es_demo = true,
            "--read-only" | "-read-only" => solo_lectura_cli = Some(true),
            "--write" => solo_lectura_cli = Some(false),
            "--scripts" if i + 1 < args.len() => {
                i += 1;
                scripts_dir = Some(PathBuf::from(&args[i]));
            }
            s if !s.starts_with('-') => {
                if s.to_lowercase().ends_with(".sql") {
                    script_inicial = Some(PathBuf::from(s));
                } else {
                    let (motor, nombre) = if s.starts_with("postgres://") || s.starts_with("postgresql://") {
                        (MotorDb::Postgres, "PostgreSQL CLI".into())
                    } else if s.starts_with("mysql://") {
                        (MotorDb::Mysql, "MySQL CLI".into())
                    } else {
                        let nom = std::path::Path::new(s)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or(s)
                            .to_string();
                        (MotorDb::Sqlite, nom)
                    };
                    conexion_cli = Some(ConexionCfg {
                        nombre,
                        motor,
                        url: s.to_string(),
                        solo_lectura: solo_lectura_cli.unwrap_or(true),
                    });
                }
            }
            _ => {}
        }
        i += 1;
    }

    let dir_scripts = scripts_dir.unwrap_or_else(scripts_dir_defecto);
    let mut app = App::nuevo(
        conexion_cli,
        solo_lectura_cli,
        dir_scripts,
        script_inicial,
        es_demo,
    );

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = ejecutar_bucle(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;
    res
}

fn ejecutar_bucle(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    while !app.salir {
        app.tick_update();
        terminal.draw(|f| ui::dibujar(f, app))?;

        if app.abrir_sql_editor {
            app.abrir_sql_editor = false;
            editar_sql_en_editor(terminal, app)?;
            continue;
        }

        if event::poll(Duration::from_millis(33))? {
            match event::read()? {
                Event::Key(k) => app.manejar_tecla(k),
                Event::Mouse(m) => app.manejar_raton(m),
                _ => {}
            }
        }
    }
    Ok(())
}

fn editar_sql_en_editor(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    let es_archivo_real = !app.es_demo && app.script_activo.is_some();
    let ruta_ed = if let Some(ref r) = app.script_activo {
        if !app.es_demo {
            let _ = fs::write(r, app.sql_texto());
            r.clone()
        } else {
            let tmp = std::env::temp_dir().join("termi-db-query.sql");
            let _ = fs::write(&tmp, app.sql_texto());
            tmp
        }
    } else {
        let tmp = std::env::temp_dir().join("termi-db-query.sql");
        let _ = fs::write(&tmp, app.sql_texto());
        tmp
    };

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;

    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".into());
    let _ = Command::new(&editor).arg(&ruta_ed).status();

    enable_raw_mode()?;
    execute!(terminal.backend_mut(), EnterAlternateScreen, EnableMouseCapture)?;
    terminal.clear()?;

    if let Ok(nuevo) = fs::read_to_string(&ruta_ed) {
        if !es_archivo_real {
            let _ = fs::remove_file(&ruta_ed);
        } else {
            app.recargar_scripts();
        }
        app.set_sql(&nuevo);
        app.sql_modificado = false;
        app.toast("SQL cargado desde $EDITOR · pulsa F5 para ejecutar");
    }
    Ok(())
}
