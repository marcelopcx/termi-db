use crate::estado::{cargar_historial, copiar_al_portapapeles, guardar_historial, ConfigApp};
use crate::motor::{
    conectar, crear_demo_sqlite, ejecutar_sql, listar_objetos, obtener_estructura,
    query_select_tabla, SesionDb,
};
use crate::scripts::{cargar_scripts, eliminar_script_papelera, guardar_script, renombrar_script};
use crate::tipos::{
    hora_actual, ColumnaEsquema, ConexionCfg, Modo, MotorDb, ObjetoDb, PanelFoco, RegistroQuery,
    ResultadoSql, ScriptSql, TabResultado, VistaSidebar,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct HitObj {
    pub rect: Rect,
    pub idx: usize,
}

pub struct App {
    pub config: ConfigApp,
    pub es_demo: bool,
    pub solo_lectura: bool,
    pub salir: bool,
    pub abrir_sql_editor: bool,

    pub conexion_actual: Option<ConexionCfg>,
    pub sesion: Option<SesionDb>,
    pub objetos: Vec<ObjetoDb>,
    pub filtro_tablas: String,
    pub sel_objeto: usize,
    pub tabla_cargada: Option<ObjetoDb>,
    pub pagina: usize,
    pub tam_pagina: usize,

    // Explorador de scripts .sql
    pub scripts_dir: PathBuf,
    pub vista_sidebar: VistaSidebar,
    pub scripts: Vec<ScriptSql>,
    pub sel_script: usize,
    pub script_activo: Option<PathBuf>,
    pub sql_modificado: bool,
    pub modal_script_nombre: String,
    pub modal_script_carpeta: String,
    pub modal_script_campo: usize,
    pub modal_es_nuevo: bool,

    pub foco: PanelFoco,
    pub tab_res: TabResultado,
    pub modo: Modo,
    pub zoom_resultados: bool,

    // Editor SQL multilínea
    pub sql_lineas: Vec<String>,
    pub sql_linea: usize,
    pub sql_col: usize,
    pub sql_scroll: usize,

    // Resultados y estructura
    pub resultado: Option<ResultadoSql>,
    pub estructura: Vec<ColumnaEsquema>,
    pub ddl_actual: String,
    pub historial: Vec<RegistroQuery>,

    // Navegación del Grid de datos
    pub grid_fila: usize,
    pub grid_col: usize,
    pub grid_scroll_y: usize,
    pub grid_scroll_x: usize,
    pub ordenar_col: Option<(usize, bool)>, // (col_idx, asc)

    // Modales
    pub sel_conexion: usize,
    pub form_nombre: String,
    pub form_motor: MotorDb,
    pub form_url: String,
    pub form_campo: usize, // 0=nombre, 1=motor, 2=url
    pub export_ruta: String,
    pub export_json: bool,

    // Hitboxes ratón
    pub area_sidebar: Rect,
    pub area_sql: Rect,
    pub area_res: Rect,
    pub hit_tab_tablas: Rect,
    pub hit_tab_scripts: Rect,
    pub hits_objetos: Vec<HitObj>,
    pub hits_scripts: Vec<HitObj>,
    pub hits_tabs: Vec<(Rect, TabResultado)>,
    pub hit_ejecutar: Rect,

    pub toast: Option<(String, Instant)>,
}

impl App {
    pub fn nuevo(
        conexion_cli: Option<ConexionCfg>,
        solo_lectura_cli: Option<bool>,
        scripts_dir: PathBuf,
        script_inicial: Option<PathBuf>,
        es_demo: bool,
    ) -> Self {
        let config = ConfigApp::cargar();
        let solo_lectura = solo_lectura_cli.unwrap_or(config.solo_lectura_defecto);
        let historial = if es_demo { Vec::new() } else { cargar_historial() };
        let scripts = if es_demo {
            scripts_demo()
        } else {
            cargar_scripts(&scripts_dir)
        };

        let mut app = Self {
            config,
            es_demo,
            solo_lectura,
            salir: false,
            abrir_sql_editor: false,
            conexion_actual: None,
            sesion: None,
            objetos: Vec::new(),
            filtro_tablas: String::new(),
            sel_objeto: 0,
            tabla_cargada: None,
            pagina: 0,
            tam_pagina: 100,
            scripts_dir,
            vista_sidebar: VistaSidebar::Tablas,
            scripts,
            sel_script: 0,
            script_activo: None,
            sql_modificado: false,
            modal_script_nombre: String::new(),
            modal_script_carpeta: String::new(),
            modal_script_campo: 0,
            modal_es_nuevo: false,
            foco: PanelFoco::Resultados,
            tab_res: TabResultado::Datos,
            modo: Modo::Normal,
            zoom_resultados: false,
            sql_lineas: vec!["-- Selecciona una tabla, abre un script .sql [S] o escribe SQL y pulsa F5".into()],
            sql_linea: 0,
            sql_col: 0,
            sql_scroll: 0,
            resultado: None,
            estructura: Vec::new(),
            ddl_actual: String::new(),
            historial,
            grid_fila: 0,
            grid_col: 0,
            grid_scroll_y: 0,
            grid_scroll_x: 0,
            ordenar_col: None,
            sel_conexion: 0,
            form_nombre: String::new(),
            form_motor: MotorDb::Postgres,
            form_url: String::new(),
            form_campo: 0,
            export_ruta: String::new(),
            export_json: false,
            area_sidebar: Rect::default(),
            area_sql: Rect::default(),
            area_res: Rect::default(),
            hit_tab_tablas: Rect::default(),
            hit_tab_scripts: Rect::default(),
            hits_objetos: Vec::new(),
            hits_scripts: Vec::new(),
            hits_tabs: Vec::new(),
            hit_ejecutar: Rect::default(),
            toast: None,
        };

        if es_demo {
            let demo_cfg = ConexionCfg {
                nombre: "Tienda Demo (SQLite)".into(),
                motor: MotorDb::Sqlite,
                url: ":memory:".into(),
                solo_lectura,
            };
            if let Ok(ses) = crear_demo_sqlite() {
                app.conexion_actual = Some(demo_cfg);
                app.sesion = Some(ses);
                app.refrescar_esquema();
                app.cargar_objeto_seleccionado();
                if let Some(first) = app.scripts.first().cloned() {
                    app.set_sql(&first.contenido);
                    app.script_activo = Some(first.ruta);
                    app.sql_modificado = false;
                    app.ejecutar_sql_actual();
                }
            }
        } else {
            if let Some(cfg) = conexion_cli {
                app.conectar_a(cfg);
            } else if let Some(cfg) = app.config.conexiones.get(app.config.conexion_activa).cloned() {
                app.conectar_a(cfg);
            } else {
                app.modo = Modo::ModalConexiones;
            }
            if let Some(ruta_sql) = script_inicial {
                if let Ok(txt) = fs::read_to_string(&ruta_sql) {
                    app.set_sql(&txt);
                    app.script_activo = Some(ruta_sql);
                    app.sql_modificado = false;
                    app.vista_sidebar = VistaSidebar::Scripts;
                }
            }
        }
        app
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn tick_update(&mut self) {
        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs(3) {
                self.toast = None;
            }
        }
    }

    pub fn set_sql(&mut self, sql: &str) {
        self.sql_lineas = if sql.is_empty() {
            vec![String::new()]
        } else {
            sql.lines().map(|s| s.to_string()).collect()
        };
        self.sql_linea = 0;
        self.sql_col = 0;
        self.sql_scroll = 0;
    }

    pub fn sql_texto(&self) -> String {
        self.sql_lineas.join("\n")
    }

    pub fn conectar_a(&mut self, cfg: ConexionCfg) {
        match conectar(&cfg) {
            Ok(ses) => {
                self.solo_lectura = cfg.solo_lectura;
                let nom = cfg.nombre.clone();
                self.conexion_actual = Some(cfg);
                self.sesion = Some(ses);
                self.sel_objeto = 0;
                self.pagina = 0;
                self.refrescar_esquema();
                self.cargar_objeto_seleccionado();
                self.toast(format!("Conectado a {nom} ✔"));
            }
            Err(e) => {
                self.toast(format!("Error al conectar: {e}"));
                self.resultado = Some(ResultadoSql {
                    columnas: Vec::new(),
                    filas: Vec::new(),
                    duracion_ms: 0,
                    mensaje: None,
                    error: Some(e),
                });
            }
        }
    }

    pub fn refrescar_esquema(&mut self) {
        if let Some(ses) = self.sesion.as_mut() {
            match listar_objetos(ses) {
                Ok(objs) => {
                    self.objetos = objs;
                    if self.sel_objeto >= self.objetos.len() {
                        self.sel_objeto = 0;
                    }
                }
                Err(e) => self.toast(format!("Error cargando tablas: {e}")),
            }
        }
    }

    pub fn objetos_filtrados(&self) -> Vec<(usize, &ObjetoDb)> {
        let q = self.filtro_tablas.trim().to_lowercase();
        self.objetos
            .iter()
            .enumerate()
            .filter(|(_, o)| q.is_empty() || o.nombre.to_lowercase().contains(&q))
            .collect()
    }

    pub fn scripts_filtrados(&self) -> Vec<(usize, &ScriptSql)> {
        let q = self.filtro_tablas.trim().to_lowercase();
        self.scripts
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                q.is_empty()
                    || s.nombre.to_lowercase().contains(&q)
                    || s.carpeta.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn recargar_scripts(&mut self) {
        if self.es_demo {
            return;
        }
        self.scripts = cargar_scripts(&self.scripts_dir);
        if self.sel_script >= self.scripts.len() && !self.scripts.is_empty() {
            self.sel_script = self.scripts.len() - 1;
        }
    }

    pub fn cargar_script_seleccionado(&mut self) {
        let script = {
            let vis = self.scripts_filtrados();
            vis.get(self.sel_script).map(|(_, s)| (*s).clone())
        };
        let Some(s) = script else {
            return;
        };
        let contenido = if !self.es_demo {
            fs::read_to_string(&s.ruta).unwrap_or(s.contenido.clone())
        } else {
            s.contenido.clone()
        };
        self.set_sql(&contenido);
        self.script_activo = Some(s.ruta);
        self.sql_modificado = false;
        self.toast(format!("Cargado {} · pulsa F5 para ejecutar", s.nombre));
    }

    pub fn guardar_script_actual(&mut self) {
        if let Some(ruta) = self.script_activo.clone() {
            let sql = self.sql_texto();
            if self.es_demo {
                if let Some(s) = self.scripts.iter_mut().find(|x| x.ruta == ruta) {
                    s.contenido = sql;
                }
                self.sql_modificado = false;
                self.toast("Script guardado (demo) ✔");
                return;
            }
            match fs::write(&ruta, &sql) {
                Ok(()) => {
                    self.sql_modificado = false;
                    self.recargar_scripts();
                    let nom = ruta
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "script.sql".into());
                    self.toast(format!("Guardado: {nom} ✔"));
                }
                Err(e) => self.toast(format!("Error guardando script: {e}")),
            }
        } else {
            self.abrir_modal_guardar_script(false);
        }
    }

    pub fn abrir_modal_guardar_script(&mut self, nuevo_vacio: bool) {
        self.modal_es_nuevo = nuevo_vacio;
        self.modal_script_nombre = if nuevo_vacio {
            String::new()
        } else {
            self.tabla_cargada
                .as_ref()
                .map(|t| format!("consulta_{}.sql", t.nombre))
                .unwrap_or_else(|| "consulta.sql".into())
        };
        self.modal_script_carpeta = self
            .conexion_actual
            .as_ref()
            .map(|c| c.nombre.clone())
            .unwrap_or_else(|| "General".into());
        self.modal_script_campo = 0;
        self.modo = Modo::ModalGuardarScript;
    }

    pub fn nombre_script_activo(&self) -> Option<String> {
        self.script_activo.as_ref().and_then(|r| {
            r.file_name().map(|n| n.to_string_lossy().to_string())
        })
    }

    pub fn cargar_objeto_seleccionado(&mut self) {
        let obj = {
            let vis = self.objetos_filtrados();
            vis.get(self.sel_objeto).map(|(_, o)| (*o).clone())
        };
        let Some(obj) = obj else {
            return;
        };
        let motor = self
            .conexion_actual
            .as_ref()
            .map(|c| c.motor)
            .unwrap_or(MotorDb::Sqlite);

        if let Some(ses) = self.sesion.as_mut() {
            if let Ok((cols, ddl)) = obtener_estructura(ses, &obj) {
                self.estructura = cols;
                self.ddl_actual = ddl;
            }
        }

        self.tabla_cargada = Some(obj.clone());
        let sql = query_select_tabla(motor, &obj, self.pagina, self.tam_pagina);
        self.set_sql(&sql);
        self.script_activo = None;
        self.sql_modificado = false;
        self.ejecutar_sql_actual();
    }

    pub fn ejecutar_sql_actual(&mut self) {
        let sql = self.sql_texto();
        let solo_l = self.solo_lectura;
        let lim = self.tam_pagina;
        let Some(ses) = self.sesion.as_mut() else {
            self.toast("Conecta una base de datos primero (F3)");
            return;
        };
        let res = ejecutar_sql(ses, &sql, solo_l, lim);
        let ok = res.error.is_none();
        let n_filas = res.filas.len();
        let ms = res.duracion_ms;

        self.historial.insert(
            0,
            RegistroQuery {
                hora: hora_actual(),
                sql: sql.replace('\n', " "),
                duracion_ms: ms,
                filas: n_filas,
                ok,
            },
        );
        self.historial.truncate(50);
        if !self.es_demo {
            guardar_historial(&self.historial);
        }

        if let Some(err) = &res.error {
            self.toast(err.clone());
        } else if let Some(msg) = &res.mensaje {
            self.toast(msg.clone());
        } else {
            self.toast(format!("{n_filas} filas en {ms} ms"));
        }

        self.resultado = Some(res);
        self.grid_fila = 0;
        self.grid_col = 0;
        self.grid_scroll_y = 0;
        self.grid_scroll_x = 0;
        self.ordenar_col = None;
    }

    pub fn manejar_tecla(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        if key.code == KeyCode::F(5) || (ctrl && key.code == KeyCode::Enter) {
            if self.modo == Modo::EditarSql {
                self.modo = Modo::Normal;
            }
            self.ejecutar_sql_actual();
            return;
        }
        if ctrl && key.code == KeyCode::Char('s') && matches!(self.modo, Modo::Normal | Modo::EditarSql) {
            self.guardar_script_actual();
            return;
        }

        match self.modo {
            Modo::Normal => self.tecla_normal(key),
            Modo::EditarSql => self.tecla_editar_sql(key),
            Modo::FiltrarTablas => self.tecla_filtrar(key),
            Modo::ModalConexiones => self.tecla_modal_conexiones(key),
            Modo::ModalNuevaConexion => self.tecla_modal_nueva_conexion(key),
            Modo::ModalCelda => {
                if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q')) {
                    self.modo = Modo::Normal;
                } else if key.code == KeyCode::Char('y') {
                    self.copiar_celda_actual();
                    self.modo = Modo::Normal;
                }
            }
            Modo::ModalExportar => self.tecla_modal_exportar(key),
            Modo::ModalGuardarScript => self.tecla_modal_guardar_script(key),
            Modo::ModalRenombrarScript => self.tecla_modal_renombrar_script(key),
            Modo::Ayuda => {
                if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?') | KeyCode::Char('q')) {
                    self.modo = Modo::Normal;
                }
            }
        }
    }

    fn tecla_normal(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl {
            match key.code {
                KeyCode::Char('c') => self.salir = true,
                KeyCode::Char('l') => {
                    self.config.mostrar_sidebar = !self.config.mostrar_sidebar;
                    self.config.guardar();
                }
                KeyCode::Char('r') => {
                    self.solo_lectura = !self.solo_lectura;
                    self.toast(if self.solo_lectura {
                        "🔒 Modo SOLO LECTURA activado"
                    } else {
                        "🔓 Escritura habilitada (INSERT/UPDATE/DELETE)"
                    });
                }
                KeyCode::Char('y') => self.copiar_fila_o_celda(true),
                KeyCode::Char('e') => self.abrir_sql_editor = true,
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => self.salir = true,
            KeyCode::Char('?') => self.modo = Modo::Ayuda,
            KeyCode::F(2) => {
                self.config.tema = self.config.tema.siguiente();
                self.config.guardar();
                self.toast(format!("Tema: {}", self.config.tema.nombre()));
            }
            KeyCode::F(3) => {
                self.modo = Modo::ModalConexiones;
            }
            KeyCode::Tab => {
                self.foco = match self.foco {
                    PanelFoco::Explorador => PanelFoco::EditorSql,
                    PanelFoco::EditorSql => PanelFoco::Resultados,
                    PanelFoco::Resultados => {
                        if self.config.mostrar_sidebar && !self.zoom_resultados {
                            PanelFoco::Explorador
                        } else {
                            PanelFoco::EditorSql
                        }
                    }
                };
            }
            KeyCode::BackTab => {
                self.foco = match self.foco {
                    PanelFoco::Explorador => PanelFoco::Resultados,
                    PanelFoco::EditorSql => {
                        if self.config.mostrar_sidebar && !self.zoom_resultados {
                            PanelFoco::Explorador
                        } else {
                            PanelFoco::Resultados
                        }
                    }
                    PanelFoco::Resultados => PanelFoco::EditorSql,
                };
            }
            KeyCode::Char('1') => {
                self.tab_res = TabResultado::Datos;
                self.foco = PanelFoco::Resultados;
            }
            KeyCode::Char('2') => {
                self.tab_res = TabResultado::Estructura;
                self.foco = PanelFoco::Resultados;
            }
            KeyCode::Char('3') => {
                self.tab_res = TabResultado::Ddl;
                self.foco = PanelFoco::Resultados;
            }
            KeyCode::Char('4') => {
                self.tab_res = TabResultado::Historial;
                self.foco = PanelFoco::Resultados;
            }
            KeyCode::Char('i') => {
                self.foco = PanelFoco::EditorSql;
                self.zoom_resultados = false;
                self.modo = Modo::EditarSql;
            }
            KeyCode::Char('e') => self.abrir_sql_editor = true,
            KeyCode::Char('z') => {
                self.zoom_resultados = !self.zoom_resultados;
                if self.zoom_resultados {
                    self.foco = PanelFoco::Resultados;
                }
            }
            KeyCode::Char('/') => {
                self.foco = PanelFoco::Explorador;
                self.modo = Modo::FiltrarTablas;
            }
            KeyCode::Char('R') => {
                self.refrescar_esquema();
                self.recargar_scripts();
                self.toast("Esquema y scripts actualizados");
            }
            KeyCode::Char('S') => {
                self.vista_sidebar = match self.vista_sidebar {
                    VistaSidebar::Tablas => VistaSidebar::Scripts,
                    VistaSidebar::Scripts => VistaSidebar::Tablas,
                };
                self.foco = PanelFoco::Explorador;
                if self.vista_sidebar == VistaSidebar::Scripts {
                    self.recargar_scripts();
                }
            }
            KeyCode::Char('n') if self.foco == PanelFoco::Explorador && self.vista_sidebar == VistaSidebar::Scripts => {
                self.abrir_modal_guardar_script(true);
            }
            KeyCode::Char('r') if self.foco == PanelFoco::Explorador && self.vista_sidebar == VistaSidebar::Scripts => {
                let nom = self
                    .scripts_filtrados()
                    .get(self.sel_script)
                    .map(|(_, s)| s.nombre.clone());
                if let Some(n) = nom {
                    self.modal_script_nombre = n;
                    self.modo = Modo::ModalRenombrarScript;
                }
            }
            KeyCode::Char('d') if self.foco == PanelFoco::Explorador && self.vista_sidebar == VistaSidebar::Scripts => {
                let sel = self
                    .scripts_filtrados()
                    .get(self.sel_script)
                    .map(|(_, s)| (*s).clone());
                if let Some(s) = sel {
                    if self.es_demo {
                        self.scripts.retain(|x| x.ruta != s.ruta);
                        self.toast(format!("Eliminado (demo): {}", s.nombre));
                    } else {
                        match eliminar_script_papelera(&s.ruta) {
                            Ok(()) => {
                                if self.script_activo.as_ref() == Some(&s.ruta) {
                                    self.script_activo = None;
                                }
                                self.recargar_scripts();
                                self.toast(format!("Enviado a Papelera: {}", s.nombre));
                            }
                            Err(e) => self.toast(format!("Error eliminando: {e}")),
                        }
                    }
                }
            }
            KeyCode::Char('y') => self.copiar_celda_actual(),
            KeyCode::Char('o') if self.foco == PanelFoco::Resultados && self.tab_res == TabResultado::Datos => {
                self.ordenar_por_columna_actual();
            }
            KeyCode::Char('x') => {
                if self.resultado.as_ref().map(|r| !r.filas.is_empty()).unwrap_or(false) {
                    let nom = self
                        .tabla_cargada
                        .as_ref()
                        .map(|t| t.nombre.clone())
                        .unwrap_or_else(|| "consulta".into());
                    self.export_json = false;
                    self.export_ruta = format!("{nom}.csv");
                    self.modo = Modo::ModalExportar;
                } else {
                    self.toast("No hay filas para exportar");
                }
            }
            KeyCode::Char('[') => {
                if self.pagina > 0 {
                    self.pagina -= 1;
                    self.cargar_objeto_seleccionado();
                }
            }
            KeyCode::Char(']') => {
                self.pagina += 1;
                self.cargar_objeto_seleccionado();
            }
            KeyCode::Enter => match self.foco {
                PanelFoco::Explorador => match self.vista_sidebar {
                    VistaSidebar::Tablas => {
                        self.pagina = 0;
                        self.cargar_objeto_seleccionado();
                        self.tab_res = TabResultado::Datos;
                        self.foco = PanelFoco::Resultados;
                    }
                    VistaSidebar::Scripts => {
                        self.cargar_script_seleccionado();
                        self.foco = PanelFoco::EditorSql;
                    }
                },
                PanelFoco::EditorSql => self.modo = Modo::EditarSql,
                PanelFoco::Resultados => match self.tab_res {
                    TabResultado::Datos => {
                        if self.resultado.as_ref().map(|r| !r.filas.is_empty()).unwrap_or(false) {
                            self.modo = Modo::ModalCelda;
                        }
                    }
                    TabResultado::Historial => {
                        if let Some(h) = self.historial.get(self.grid_fila).cloned() {
                            self.set_sql(&h.sql);
                            self.script_activo = None;
                            self.sql_modificado = false;
                            self.foco = PanelFoco::EditorSql;
                            self.toast("Consulta cargada desde el historial · pulsa F5");
                        }
                    }
                    _ => {}
                },
            },
            KeyCode::Down | KeyCode::Char('j') => self.mover_abajo(1),
            KeyCode::Up | KeyCode::Char('k') => self.mover_arriba(1),
            KeyCode::PageDown => self.mover_abajo(15),
            KeyCode::PageUp => self.mover_arriba(15),
            KeyCode::Right | KeyCode::Char('l') if self.foco == PanelFoco::Resultados => {
                let n_cols = self.resultado.as_ref().map(|r| r.columnas.len()).unwrap_or(0);
                if n_cols > 0 && self.grid_col + 1 < n_cols {
                    self.grid_col += 1;
                }
            }
            KeyCode::Left | KeyCode::Char('h') if self.foco == PanelFoco::Resultados => {
                self.grid_col = self.grid_col.saturating_sub(1);
            }
            _ => {}
        }
    }

    fn mover_abajo(&mut self, n: usize) {
        match self.foco {
            PanelFoco::Explorador => match self.vista_sidebar {
                VistaSidebar::Tablas => {
                    let len = self.objetos_filtrados().len();
                    if len > 0 {
                        self.sel_objeto = (self.sel_objeto + n).min(len - 1);
                    }
                }
                VistaSidebar::Scripts => {
                    let len = self.scripts_filtrados().len();
                    if len > 0 {
                        self.sel_script = (self.sel_script + n).min(len - 1);
                    }
                }
            },
            PanelFoco::EditorSql => {
                self.sql_scroll = self.sql_scroll.saturating_add(n);
            }
            PanelFoco::Resultados => {
                let len = match self.tab_res {
                    TabResultado::Datos => self.resultado.as_ref().map(|r| r.filas.len()).unwrap_or(0),
                    TabResultado::Estructura => self.estructura.len(),
                    TabResultado::Ddl => self.ddl_actual.lines().count(),
                    TabResultado::Historial => self.historial.len(),
                };
                if len > 0 {
                    self.grid_fila = (self.grid_fila + n).min(len - 1);
                }
            }
        }
    }

    fn mover_arriba(&mut self, n: usize) {
        match self.foco {
            PanelFoco::Explorador => match self.vista_sidebar {
                VistaSidebar::Tablas => self.sel_objeto = self.sel_objeto.saturating_sub(n),
                VistaSidebar::Scripts => self.sel_script = self.sel_script.saturating_sub(n),
            },
            PanelFoco::EditorSql => {
                self.sql_scroll = self.sql_scroll.saturating_sub(n);
            }
            PanelFoco::Resultados => {
                self.grid_fila = self.grid_fila.saturating_sub(n);
            }
        }
    }

    fn ordenar_por_columna_actual(&mut self) {
        let col = self.grid_col;
        let asc = match self.ordenar_col {
            Some((c, a)) if c == col => !a,
            _ => true,
        };
        if let Some(res) = self.resultado.as_mut() {
            res.filas.sort_by(|a, b| {
                let va = a.get(col).map(|s| s.as_str()).unwrap_or("");
                let vb = b.get(col).map(|s| s.as_str()).unwrap_or("");
                let ord = match (va.parse::<f64>(), vb.parse::<f64>()) {
                    (Ok(na), Ok(nb)) => na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal),
                    _ => va.to_lowercase().cmp(&vb.to_lowercase()),
                };
                if asc { ord } else { ord.reverse() }
            });
            let nom = res.columnas.get(col).cloned().unwrap_or_default();
            self.ordenar_col = Some((col, asc));
            self.toast(format!("Ordenado por {nom} ({})", if asc { "ASC" } else { "DESC" }));
        }
    }

    pub fn valor_celda_actual(&self) -> Option<(String, String)> {
        let res = self.resultado.as_ref()?;
        let col = res.columnas.get(self.grid_col)?.clone();
        let val = res.filas.get(self.grid_fila)?.get(self.grid_col)?.clone();
        Some((col, val))
    }

    pub fn copiar_celda_actual(&mut self) {
        if let Some((_, val)) = self.valor_celda_actual() {
            match copiar_al_portapapeles(&val) {
                Ok(_) => self.toast("Celda copiada al portapapeles"),
                Err(e) => self.toast(e),
            }
        }
    }

    pub fn copiar_fila_o_celda(&mut self, como_json: bool) {
        let Some(res) = &self.resultado else {
            return;
        };
        let Some(fila) = res.filas.get(self.grid_fila) else {
            return;
        };
        let texto = if como_json {
            let mut map = serde_json::Map::new();
            for (k, v) in res.columnas.iter().zip(fila.iter()) {
                if v == "NULL" {
                    map.insert(k.clone(), serde_json::Value::Null);
                } else if let Ok(n) = v.parse::<i64>() {
                    map.insert(k.clone(), serde_json::Value::from(n));
                } else if let Ok(f) = v.parse::<f64>() {
                    map.insert(k.clone(), serde_json::Value::from(f));
                } else {
                    map.insert(k.clone(), serde_json::Value::from(v.clone()));
                }
            }
            serde_json::to_string_pretty(&map).unwrap_or_default()
        } else {
            fila.join("\t")
        };
        match copiar_al_portapapeles(&texto) {
            Ok(_) => self.toast("Fila copiada como JSON al portapapeles"),
            Err(e) => self.toast(e),
        }
    }

    fn tecla_editar_sql(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl {
            match key.code {
                KeyCode::Char('e') => {
                    self.modo = Modo::Normal;
                    self.abrir_sql_editor = true;
                }
                KeyCode::Char('u') => {
                    self.sql_lineas = vec![String::new()];
                    self.sql_linea = 0;
                    self.sql_col = 0;
                }
                _ => {}
            }
            return;
        }
        match key.code {
            KeyCode::Esc => self.modo = Modo::Normal,
            KeyCode::Enter => {
                let cur = self.sql_lineas[self.sql_linea].clone();
                let chars: Vec<char> = cur.chars().collect();
                let col = self.sql_col.min(chars.len());
                let izq: String = chars[..col].iter().collect();
                let der: String = chars[col..].iter().collect();
                self.sql_lineas[self.sql_linea] = izq;
                self.sql_linea += 1;
                self.sql_lineas.insert(self.sql_linea, der);
                self.sql_col = 0;
                self.sql_modificado = true;
            }
            KeyCode::Backspace => {
                if self.sql_col > 0 {
                    let mut chars: Vec<char> = self.sql_lineas[self.sql_linea].chars().collect();
                    let col = self.sql_col.min(chars.len());
                    if col > 0 {
                        chars.remove(col - 1);
                        self.sql_lineas[self.sql_linea] = chars.into_iter().collect();
                        self.sql_col = col - 1;
                        self.sql_modificado = true;
                    }
                } else if self.sql_linea > 0 {
                    let resto = self.sql_lineas.remove(self.sql_linea);
                    self.sql_linea -= 1;
                    self.sql_col = self.sql_lineas[self.sql_linea].chars().count();
                    self.sql_lineas[self.sql_linea].push_str(&resto);
                    self.sql_modificado = true;
                }
            }
            KeyCode::Up => {
                self.sql_linea = self.sql_linea.saturating_sub(1);
                let l = self.sql_lineas[self.sql_linea].chars().count();
                self.sql_col = self.sql_col.min(l);
            }
            KeyCode::Down => {
                if self.sql_linea + 1 < self.sql_lineas.len() {
                    self.sql_linea += 1;
                    let l = self.sql_lineas[self.sql_linea].chars().count();
                    self.sql_col = self.sql_col.min(l);
                }
            }
            KeyCode::Left => self.sql_col = self.sql_col.saturating_sub(1),
            KeyCode::Right => {
                let l = self.sql_lineas[self.sql_linea].chars().count();
                if self.sql_col < l {
                    self.sql_col += 1;
                }
            }
            KeyCode::Tab => {
                let mut chars: Vec<char> = self.sql_lineas[self.sql_linea].chars().collect();
                let col = self.sql_col.min(chars.len());
                chars.insert(col, ' ');
                chars.insert(col, ' ');
                self.sql_lineas[self.sql_linea] = chars.into_iter().collect();
                self.sql_col = col + 2;
            }
            KeyCode::Char(c) => {
                let mut chars: Vec<char> = self.sql_lineas[self.sql_linea].chars().collect();
                let col = self.sql_col.min(chars.len());
                chars.insert(col, c);
                self.sql_lineas[self.sql_linea] = chars.into_iter().collect();
                self.sql_col = col + 1;
                self.sql_modificado = true;
            }
            _ => {}
        }
    }

    fn tecla_filtrar(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.filtro_tablas.clear();
                self.sel_objeto = 0;
                self.modo = Modo::Normal;
            }
            KeyCode::Enter => self.modo = Modo::Normal,
            KeyCode::Backspace => {
                self.filtro_tablas.pop();
                self.sel_objeto = 0;
            }
            KeyCode::Char(c) => {
                self.filtro_tablas.push(c);
                self.sel_objeto = 0;
            }
            _ => {}
        }
    }

    fn tecla_modal_conexiones(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.modo = Modo::Normal,
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.config.conexiones.is_empty() {
                    self.sel_conexion = (self.sel_conexion + 1).min(self.config.conexiones.len() - 1);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.sel_conexion = self.sel_conexion.saturating_sub(1);
            }
            KeyCode::Char('n') => {
                self.form_nombre.clear();
                self.form_motor = MotorDb::Postgres;
                self.form_url = "postgres://usuario:clave@localhost:5432/mi_db".into();
                self.form_campo = 0;
                self.modo = Modo::ModalNuevaConexion;
            }
            KeyCode::Char('d') => {
                if self.sel_conexion < self.config.conexiones.len() {
                    self.config.conexiones.remove(self.sel_conexion);
                    if self.sel_conexion >= self.config.conexiones.len() && !self.config.conexiones.is_empty() {
                        self.sel_conexion = self.config.conexiones.len() - 1;
                    }
                    self.config.guardar();
                    self.toast("Conexión eliminada");
                }
            }
            KeyCode::Enter => {
                if let Some(cfg) = self.config.conexiones.get(self.sel_conexion).cloned() {
                    self.config.conexion_activa = self.sel_conexion;
                    self.config.guardar();
                    self.modo = Modo::Normal;
                    self.conectar_a(cfg);
                }
            }
            _ => {}
        }
    }

    fn tecla_modal_nueva_conexion(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.modo = Modo::ModalConexiones,
            KeyCode::Tab | KeyCode::Down => {
                self.form_campo = (self.form_campo + 1) % 3;
            }
            KeyCode::Up => {
                self.form_campo = if self.form_campo == 0 { 2 } else { self.form_campo - 1 };
            }
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if self.form_campo == 1 => {
                self.form_motor = self.form_motor.siguiente();
                self.form_url = match self.form_motor {
                    MotorDb::Sqlite => "~/datos.sqlite".into(),
                    MotorDb::Postgres => "postgres://usuario:clave@localhost:5432/mi_db".into(),
                    MotorDb::Mysql => "mysql://usuario:clave@localhost:3306/mi_db".into(),
                };
            }
            KeyCode::Enter => {
                let nom = self.form_nombre.trim().to_string();
                let url = self.form_url.trim().to_string();
                if !url.is_empty() {
                    let cfg = ConexionCfg {
                        nombre: if nom.is_empty() {
                            format!("{} local", self.form_motor.nombre())
                        } else {
                            nom
                        },
                        motor: self.form_motor,
                        url,
                        solo_lectura: self.config.solo_lectura_defecto,
                    };
                    self.config.conexiones.push(cfg.clone());
                    self.sel_conexion = self.config.conexiones.len() - 1;
                    self.config.conexion_activa = self.sel_conexion;
                    self.config.guardar();
                    self.modo = Modo::Normal;
                    self.conectar_a(cfg);
                }
            }
            KeyCode::Backspace => {
                if self.form_campo == 0 {
                    self.form_nombre.pop();
                } else if self.form_campo == 2 {
                    self.form_url.pop();
                }
            }
            KeyCode::Char(c) => {
                if self.form_campo == 0 {
                    self.form_nombre.push(c);
                } else if self.form_campo == 2 {
                    self.form_url.push(c);
                }
            }
            _ => {}
        }
    }

    fn tecla_modal_exportar(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.modo = Modo::Normal,
            KeyCode::Tab => {
                self.export_json = !self.export_json;
                if self.export_json && self.export_ruta.ends_with(".csv") {
                    self.export_ruta = self.export_ruta.trim_end_matches(".csv").to_string() + ".json";
                } else if !self.export_json && self.export_ruta.ends_with(".json") {
                    self.export_ruta = self.export_ruta.trim_end_matches(".json").to_string() + ".csv";
                }
            }
            KeyCode::Enter => {
                let ruta = self.export_ruta.trim().to_string();
                if !ruta.is_empty() {
                    match self.exportar_resultado(&ruta) {
                        Ok(n) => self.toast(format!("Exportadas {n} filas en {ruta} ✔")),
                        Err(e) => self.toast(format!("Error al exportar: {e}")),
                    }
                }
                self.modo = Modo::Normal;
            }
            KeyCode::Backspace => {
                self.export_ruta.pop();
            }
            KeyCode::Char(c) => self.export_ruta.push(c),
            _ => {}
        }
    }

    fn exportar_resultado(&self, ruta: &str) -> Result<usize, String> {
        let Some(res) = &self.resultado else {
            return Err("Sin resultados".into());
        };
        if self.export_json {
            let arr: Vec<serde_json::Value> = res
                .filas
                .iter()
                .map(|f| {
                    let mut m = serde_json::Map::new();
                    for (k, v) in res.columnas.iter().zip(f.iter()) {
                        if v == "NULL" {
                            m.insert(k.clone(), serde_json::Value::Null);
                        } else {
                            m.insert(k.clone(), serde_json::Value::from(v.clone()));
                        }
                    }
                    serde_json::Value::Object(m)
                })
                .collect();
            let json = serde_json::to_string_pretty(&arr).map_err(|e| e.to_string())?;
            fs::write(ruta, json).map_err(|e| e.to_string())?;
        } else {
            let mut csv = String::new();
            csv.push_str(
                &res.columnas
                    .iter()
                    .map(|c| escapar_csv(c))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            csv.push('\n');
            for f in &res.filas {
                csv.push_str(
                    &f.iter()
                        .map(|v| if v == "NULL" { String::new() } else { escapar_csv(v) })
                        .collect::<Vec<_>>()
                        .join(","),
                );
                csv.push('\n');
            }
            fs::write(ruta, csv).map_err(|e| e.to_string())?;
        }
        Ok(res.filas.len())
    }

    fn tecla_modal_guardar_script(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('u') {
            if self.modal_script_campo == 0 {
                self.modal_script_nombre.clear();
            } else {
                self.modal_script_carpeta.clear();
            }
            return;
        }
        match key.code {
            KeyCode::Esc => self.modo = Modo::Normal,
            KeyCode::Tab | KeyCode::Down | KeyCode::Up => {
                self.modal_script_campo = 1 - self.modal_script_campo;
            }
            KeyCode::Enter => {
                let nom = self.modal_script_nombre.trim().to_string();
                let carp = self.modal_script_carpeta.trim().to_string();
                if !nom.is_empty() {
                    let contenido = if self.modal_es_nuevo {
                        format!("-- {}\nSELECT 1;\n", nom)
                    } else {
                        self.sql_texto()
                    };
                    if self.es_demo {
                        let nom_f = if nom.ends_with(".sql") { nom } else { format!("{nom}.sql") };
                        let ruta = PathBuf::from(format!("~/sql/{carp}/{nom_f}"));
                        self.scripts.push(ScriptSql {
                            nombre: nom_f.clone(),
                            carpeta: if carp.is_empty() { "General".into() } else { carp },
                            ruta: ruta.clone(),
                            contenido: contenido.clone(),
                        });
                        if self.modal_es_nuevo {
                            self.set_sql(&contenido);
                        }
                        self.script_activo = Some(ruta);
                        self.sql_modificado = false;
                        self.vista_sidebar = VistaSidebar::Scripts;
                        self.toast(format!("Guardado (demo): {nom_f} ✔"));
                    } else {
                        match guardar_script(&self.scripts_dir, &carp, &nom, &contenido) {
                            Ok(sc) => {
                                if self.modal_es_nuevo {
                                    self.set_sql(&sc.contenido);
                                }
                                self.script_activo = Some(sc.ruta.clone());
                                self.sql_modificado = false;
                                self.recargar_scripts();
                                self.vista_sidebar = VistaSidebar::Scripts;
                                self.toast(format!("Script guardado: {} ✔", sc.nombre));
                            }
                            Err(e) => self.toast(format!("Error: {e}")),
                        }
                    }
                }
                self.modo = if self.modal_es_nuevo {
                    self.foco = PanelFoco::EditorSql;
                    Modo::EditarSql
                } else {
                    Modo::Normal
                };
            }
            KeyCode::Backspace => {
                if self.modal_script_campo == 0 {
                    self.modal_script_nombre.pop();
                } else {
                    self.modal_script_carpeta.pop();
                }
            }
            KeyCode::Char(c) => {
                if self.modal_script_campo == 0 {
                    self.modal_script_nombre.push(c);
                } else {
                    self.modal_script_carpeta.push(c);
                }
            }
            _ => {}
        }
    }

    fn tecla_modal_renombrar_script(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.modo = Modo::Normal,
            KeyCode::Enter => {
                let nuevo = self.modal_script_nombre.trim().to_string();
                let sel = self
                    .scripts_filtrados()
                    .get(self.sel_script)
                    .map(|(_, s)| (*s).clone());
                if let (Some(sc), false) = (sel, nuevo.is_empty()) {
                    if self.es_demo {
                        if let Some(x) = self.scripts.iter_mut().find(|s| s.ruta == sc.ruta) {
                            x.nombre = if nuevo.ends_with(".sql") { nuevo } else { format!("{nuevo}.sql") };
                        }
                        self.toast("Script renombrado (demo)");
                    } else {
                        match renombrar_script(&sc, &nuevo) {
                            Ok(nueva_ruta) => {
                                if self.script_activo.as_ref() == Some(&sc.ruta) {
                                    self.script_activo = Some(nueva_ruta);
                                }
                                self.recargar_scripts();
                                self.toast("Script renombrado ✔");
                            }
                            Err(e) => self.toast(format!("Error renombrando: {e}")),
                        }
                    }
                }
                self.modo = Modo::Normal;
            }
            KeyCode::Backspace => {
                self.modal_script_nombre.pop();
            }
            KeyCode::Char(c) => self.modal_script_nombre.push(c),
            _ => {}
        }
    }

    pub fn manejar_raton(&mut self, ev: MouseEvent) {
        if self.modo != Modo::Normal {
            return;
        }
        let (x, y) = (ev.column, ev.row);
        match ev.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if contiene(self.hit_ejecutar, x, y) {
                    self.ejecutar_sql_actual();
                    return;
                }
                if contiene(self.hit_tab_tablas, x, y) {
                    self.vista_sidebar = VistaSidebar::Tablas;
                    self.foco = PanelFoco::Explorador;
                    return;
                }
                if contiene(self.hit_tab_scripts, x, y) {
                    self.vista_sidebar = VistaSidebar::Scripts;
                    self.foco = PanelFoco::Explorador;
                    self.recargar_scripts();
                    return;
                }
                for h in &self.hits_scripts {
                    if contiene(h.rect, x, y) {
                        self.foco = PanelFoco::Explorador;
                        self.sel_script = h.idx;
                        self.cargar_script_seleccionado();
                        return;
                    }
                }
                for h in &self.hits_objetos {
                    if contiene(h.rect, x, y) {
                        self.foco = PanelFoco::Explorador;
                        self.sel_objeto = h.idx;
                        self.pagina = 0;
                        self.cargar_objeto_seleccionado();
                        return;
                    }
                }
                for (r, tab) in &self.hits_tabs {
                    if contiene(*r, x, y) {
                        self.foco = PanelFoco::Resultados;
                        self.tab_res = *tab;
                        self.grid_fila = 0;
                        return;
                    }
                }
                if contiene(self.area_sidebar, x, y) {
                    self.foco = PanelFoco::Explorador;
                } else if contiene(self.area_sql, x, y) {
                    self.foco = PanelFoco::EditorSql;
                } else if contiene(self.area_res, x, y) {
                    self.foco = PanelFoco::Resultados;
                }
            }
            MouseEventKind::Down(MouseButton::Right) => {
                self.copiar_fila_o_celda(true);
            }
            MouseEventKind::ScrollDown => {
                if contiene(self.area_res, x, y) {
                    self.foco = PanelFoco::Resultados;
                    self.mover_abajo(3);
                } else if contiene(self.area_sidebar, x, y) {
                    self.foco = PanelFoco::Explorador;
                    self.mover_abajo(1);
                }
            }
            MouseEventKind::ScrollUp => {
                if contiene(self.area_res, x, y) {
                    self.foco = PanelFoco::Resultados;
                    self.mover_arriba(3);
                } else if contiene(self.area_sidebar, x, y) {
                    self.foco = PanelFoco::Explorador;
                    self.mover_arriba(1);
                }
            }
            _ => {}
        }
    }
}

fn escapar_csv(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn contiene(r: Rect, x: u16, y: u16) -> bool {
    r.width > 0 && r.height > 0 && x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}

fn scripts_demo() -> Vec<ScriptSql> {
    vec![
        ScriptSql {
            nombre: "top_clientes.sql".into(),
            carpeta: "Reportes".into(),
            ruta: PathBuf::from("~/sql/Reportes/top_clientes.sql"),
            contenido: "SELECT u.nombre, u.plan, u.pais,\n       COUNT(p.id) AS pedidos,\n       ROUND(COALESCE(SUM(p.total), 0), 2) AS gasto_total\nFROM usuarios u\nLEFT JOIN pedidos p ON p.usuario_id = u.id\nGROUP BY u.id\nORDER BY gasto_total DESC;".into(),
        },
        ScriptSql {
            nombre: "pedidos_pendientes.sql".into(),
            carpeta: "Reportes".into(),
            ruta: PathBuf::from("~/sql/Reportes/pedidos_pendientes.sql"),
            contenido: "SELECT p.id, u.nombre AS cliente, p.total, p.items, p.creado_en\nFROM pedidos p\nJOIN usuarios u ON u.id = p.usuario_id\nWHERE p.estado = 'pendiente'\nORDER BY p.creado_en DESC;".into(),
        },
        ScriptSql {
            nombre: "inventario_bajo.sql".into(),
            carpeta: "Operaciones".into(),
            ruta: PathBuf::from("~/sql/Operaciones/inventario_bajo.sql"),
            contenido: "SELECT sku, nombre, categoria, precio, stock\nFROM productos\nWHERE stock < 25\nORDER BY stock ASC;".into(),
        },
    ]
}
