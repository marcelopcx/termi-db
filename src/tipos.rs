use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tema {
    DbDark,
    CatppuccinMocha,
    TokyoNight,
    GruvboxDark,
    Nord,
}

impl Tema {
    pub fn siguiente(self) -> Self {
        match self {
            Self::DbDark => Self::CatppuccinMocha,
            Self::CatppuccinMocha => Self::TokyoNight,
            Self::TokyoNight => Self::GruvboxDark,
            Self::GruvboxDark => Self::Nord,
            Self::Nord => Self::DbDark,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::DbDark => "DB Dark",
            Self::CatppuccinMocha => "Catppuccin",
            Self::TokyoNight => "Tokyo Night",
            Self::GruvboxDark => "Gruvbox",
            Self::Nord => "Nord",
        }
    }

    pub fn paleta(self) -> Paleta {
        match self {
            Self::DbDark => Paleta {
                canvas: Color::Rgb(15, 19, 26),
                sidebar: Color::Rgb(19, 24, 33),
                panel: Color::Rgb(26, 33, 45),
                sel: Color::Rgb(35, 50, 72),
                borde: Color::Rgb(46, 58, 76),
                borde_activo: Color::Rgb(56, 189, 248),
                texto: Color::Rgb(233, 238, 246),
                tenue: Color::Rgb(136, 150, 171),
                acento: Color::Rgb(56, 189, 248),
                acento_oscuro: Color::Rgb(15, 22, 32),
                azul: Color::Rgb(96, 165, 250),
                exito: Color::Rgb(74, 222, 128),
                aviso: Color::Rgb(251, 191, 36),
                peligro: Color::Rgb(248, 113, 113),
                morado: Color::Rgb(192, 132, 252),
                fila_alt: Color::Rgb(20, 26, 36),
            },
            Self::CatppuccinMocha => Paleta {
                canvas: Color::Rgb(30, 30, 46),
                sidebar: Color::Rgb(24, 24, 37),
                panel: Color::Rgb(36, 36, 54),
                sel: Color::Rgb(49, 50, 68),
                borde: Color::Rgb(69, 71, 90),
                borde_activo: Color::Rgb(137, 220, 235),
                texto: Color::Rgb(205, 214, 244),
                tenue: Color::Rgb(147, 153, 178),
                acento: Color::Rgb(137, 220, 235),
                acento_oscuro: Color::Rgb(24, 24, 37),
                azul: Color::Rgb(137, 180, 250),
                exito: Color::Rgb(166, 227, 161),
                aviso: Color::Rgb(249, 226, 175),
                peligro: Color::Rgb(243, 139, 168),
                morado: Color::Rgb(203, 166, 247),
                fila_alt: Color::Rgb(34, 34, 52),
            },
            Self::TokyoNight => Paleta {
                canvas: Color::Rgb(26, 27, 38),
                sidebar: Color::Rgb(22, 22, 30),
                panel: Color::Rgb(36, 40, 59),
                sel: Color::Rgb(49, 56, 86),
                borde: Color::Rgb(65, 72, 104),
                borde_activo: Color::Rgb(125, 207, 255),
                texto: Color::Rgb(192, 202, 245),
                tenue: Color::Rgb(120, 128, 168),
                acento: Color::Rgb(125, 207, 255),
                acento_oscuro: Color::Rgb(22, 22, 30),
                azul: Color::Rgb(122, 162, 247),
                exito: Color::Rgb(115, 218, 202),
                aviso: Color::Rgb(224, 175, 104),
                peligro: Color::Rgb(247, 118, 142),
                morado: Color::Rgb(187, 154, 247),
                fila_alt: Color::Rgb(31, 33, 47),
            },
            Self::GruvboxDark => Paleta {
                canvas: Color::Rgb(29, 32, 33),
                sidebar: Color::Rgb(40, 40, 40),
                panel: Color::Rgb(50, 48, 47),
                sel: Color::Rgb(69, 64, 61),
                borde: Color::Rgb(80, 73, 69),
                borde_activo: Color::Rgb(131, 165, 152),
                texto: Color::Rgb(235, 219, 178),
                tenue: Color::Rgb(168, 153, 132),
                acento: Color::Rgb(131, 165, 152),
                acento_oscuro: Color::Rgb(29, 32, 33),
                azul: Color::Rgb(131, 165, 152),
                exito: Color::Rgb(184, 187, 38),
                aviso: Color::Rgb(250, 189, 47),
                peligro: Color::Rgb(251, 73, 52),
                morado: Color::Rgb(211, 134, 155),
                fila_alt: Color::Rgb(35, 38, 39),
            },
            Self::Nord => Paleta {
                canvas: Color::Rgb(46, 52, 64),
                sidebar: Color::Rgb(38, 44, 54),
                panel: Color::Rgb(59, 66, 82),
                sel: Color::Rgb(67, 76, 94),
                borde: Color::Rgb(76, 86, 106),
                borde_activo: Color::Rgb(136, 192, 208),
                texto: Color::Rgb(236, 239, 244),
                tenue: Color::Rgb(148, 160, 180),
                acento: Color::Rgb(136, 192, 208),
                acento_oscuro: Color::Rgb(38, 44, 54),
                azul: Color::Rgb(129, 161, 193),
                exito: Color::Rgb(163, 190, 140),
                aviso: Color::Rgb(235, 203, 139),
                peligro: Color::Rgb(191, 97, 106),
                morado: Color::Rgb(180, 142, 173),
                fila_alt: Color::Rgb(52, 58, 72),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Paleta {
    pub canvas: Color,
    pub sidebar: Color,
    pub panel: Color,
    pub sel: Color,
    pub borde: Color,
    pub borde_activo: Color,
    pub texto: Color,
    pub tenue: Color,
    pub acento: Color,
    pub acento_oscuro: Color,
    pub azul: Color,
    pub exito: Color,
    pub aviso: Color,
    pub peligro: Color,
    pub morado: Color,
    pub fila_alt: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotorDb {
    Sqlite,
    Postgres,
    Mysql,
}

impl MotorDb {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Sqlite => "SQLite",
            Self::Postgres => "PostgreSQL",
            Self::Mysql => "MySQL",
        }
    }

    pub fn corto(self) -> &'static str {
        match self {
            Self::Sqlite => "SQLITE",
            Self::Postgres => "PG",
            Self::Mysql => "MYSQL",
        }
    }

    pub fn siguiente(self) -> Self {
        match self {
            Self::Sqlite => Self::Postgres,
            Self::Postgres => Self::Mysql,
            Self::Mysql => Self::Sqlite,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConexionCfg {
    pub nombre: String,
    pub motor: MotorDb,
    /// Ruta a archivo .db/.sqlite o URL postgres:// / mysql://
    pub url: String,
    #[serde(default = "default_true")]
    pub solo_lectura: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone)]
pub struct ObjetoDb {
    pub esquema: String,
    pub nombre: String,
    pub tipo: TipoObjeto,
    pub filas_est: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoObjeto {
    Tabla,
    Vista,
}

#[derive(Debug, Clone)]
pub struct ColumnaEsquema {
    pub nombre: String,
    pub tipo: String,
    pub nullable: bool,
    pub pk: bool,
    pub defecto: String,
}

#[derive(Debug, Clone)]
pub struct ResultadoSql {
    pub columnas: Vec<String>,
    pub filas: Vec<Vec<String>>,
    pub duracion_ms: u64,
    pub mensaje: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistroQuery {
    pub hora: String,
    pub sql: String,
    pub duracion_ms: u64,
    pub filas: usize,
    pub ok: bool,
}

#[derive(Debug, Clone)]
pub struct ScriptSql {
    pub nombre: String,
    pub carpeta: String,
    pub ruta: PathBuf,
    pub contenido: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VistaSidebar {
    Tablas,
    Scripts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelFoco {
    Explorador,
    EditorSql,
    Resultados,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabResultado {
    Datos,
    Estructura,
    Ddl,
    Historial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Normal,
    EditarSql,
    FiltrarTablas,
    ModalConexiones,
    ModalNuevaConexion,
    ModalCelda,
    ModalExportar,
    ModalGuardarScript,
    ModalRenombrarScript,
    Ayuda,
}

pub fn config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("termi-db")
}

pub fn scripts_dir_defecto() -> PathBuf {
    if let Ok(d) = std::env::var("TERMI_DB_SCRIPTS_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("sql")
}

pub fn hora_actual() -> String {
    let out = Command::new("date").arg("+%H:%M:%S").output().ok();
    if let Some(o) = out {
        let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !s.is_empty() {
            return s;
        }
    }
    "--:--:--".into()
}
