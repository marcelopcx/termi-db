use crate::app::{App, HitObj};
use crate::tipos::{Modo, Paleta, PanelFoco, TabResultado, TipoObjeto, VistaSidebar};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

pub fn dibujar(f: &mut Frame, app: &mut App) {
    let p = app.config.tema.paleta();
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(p.canvas).fg(p.texto)), area);

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top bar
            Constraint::Min(10),   // Cuerpo
            Constraint::Length(1), // Bottom bar
        ])
        .split(area);

    dibujar_top_bar(f, app, root[0], &p);
    dibujar_cuerpo(f, app, root[1], &p);
    dibujar_barra_inferior(f, app, root[2], &p);

    match app.modo {
        Modo::ModalConexiones => dibujar_modal_conexiones(f, app, area, &p),
        Modo::ModalNuevaConexion => dibujar_modal_nueva_conexion(f, app, area, &p),
        Modo::ModalCelda => dibujar_modal_celda(f, app, area, &p),
        Modo::ModalExportar => dibujar_modal_exportar(f, app, area, &p),
        Modo::ModalGuardarScript => dibujar_modal_guardar_script(f, app, area, &p),
        Modo::ModalRenombrarScript => dibujar_modal_renombrar_script(f, app, area, &p),
        Modo::Ayuda => dibujar_modal_ayuda(f, area, &p),
        _ => {}
    }
}

fn dibujar_top_bar(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let st = Style::default().bg(p.panel).fg(p.texto);
    f.render_widget(Block::default().style(st), area);

    let mut izq = vec![
        Span::styled(" ◈ ", Style::default().fg(p.acento).bg(p.panel)),
        Span::styled(
            "TERMI-DB",
            Style::default()
                .fg(p.texto)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  ", st),
    ];
    if let Some(cfg) = &app.conexion_actual {
        izq.push(Span::styled(
            format!(" {} ", cfg.motor.corto()),
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.acento)
                .add_modifier(Modifier::BOLD),
        ));
        izq.push(Span::styled(
            format!(" {} ", cfg.nombre),
            Style::default().fg(p.texto).bg(p.panel),
        ));
    } else {
        izq.push(Span::styled(
            " Sin conexión [F3] ",
            Style::default().fg(p.tenue).bg(p.panel),
        ));
    }

    if app.solo_lectura {
        izq.push(Span::styled(" ", st));
        izq.push(Span::styled(
            " SOLO LECTURA ",
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.aviso)
                .add_modifier(Modifier::BOLD),
        ));
    } else {
        izq.push(Span::styled(" ", st));
        izq.push(Span::styled(
            " ESCRITURA ",
            Style::default()
                .fg(p.acento_oscuro)
                .bg(p.peligro)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let centro = if let Some((msg, _)) = &app.toast {
        vec![Span::styled(
            format!(" {msg} "),
            Style::default()
                .fg(p.exito)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        )]
    } else {
        Vec::new()
    };

    let mut der = vec![Span::styled(
        format!("{} ", app.config.tema.nombre()),
        Style::default().fg(p.tenue).bg(p.panel),
    )];
    if app.es_demo {
        der.push(Span::styled(
            " Demo ",
            Style::default()
                .fg(p.aviso)
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(48),
            Constraint::Min(10),
            Constraint::Length(22),
        ])
        .split(area);

    f.render_widget(Paragraph::new(Line::from(izq)).style(st), cols[0]);
    f.render_widget(
        Paragraph::new(Line::from(centro))
            .alignment(Alignment::Center)
            .style(st),
        cols[1],
    );
    f.render_widget(
        Paragraph::new(Line::from(der))
            .alignment(Alignment::Right)
            .style(st),
        cols[2],
    );
}

fn dibujar_cuerpo(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    if app.zoom_resultados {
        app.area_sidebar = Rect::default();
        app.area_sql = Rect::default();
        app.hits_objetos.clear();
        dibujar_resultados(f, app, area, p);
        return;
    }

    let derecha = if app.config.mostrar_sidebar && area.width >= 96 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(28), Constraint::Min(60)])
            .split(area);
        dibujar_explorador(f, app, cols[0], p);
        cols[1]
    } else {
        app.area_sidebar = Rect::default();
        app.hits_objetos.clear();
        area
    };

    let split = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(derecha);

    dibujar_editor_sql(f, app, split[0], p);
    dibujar_resultados(f, app, split[1], p);
}

fn dibujar_explorador(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    app.area_sidebar = area;
    app.hits_objetos.clear();
    app.hits_scripts.clear();
    let enf = app.foco == PanelFoco::Explorador || app.modo == Modo::FiltrarTablas;

    let bloque = Block::default()
        .title(" Explorador [S] ")
        .title_style(
            Style::default()
                .fg(if enf { p.acento } else { p.tenue })
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if enf { p.borde_activo } else { p.borde }))
        .style(Style::default().bg(p.sidebar).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    let partes = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Tabs Tablas / Scripts
            Constraint::Length(1), // Filtro /
            Constraint::Length(1), // Separador
            Constraint::Min(3),    // Lista
        ])
        .split(inner);

    let t_act = app.vista_sidebar == VistaSidebar::Tablas;
    let lbl_tablas = format!(" Tablas({}) ", app.objetos.len());
    let lbl_scripts = format!(" Scripts({}) ", app.scripts.len());
    let wt = lbl_tablas.width() as u16;
    let ws = lbl_scripts.width() as u16;
    app.hit_tab_tablas = Rect::new(partes[0].x + 1, partes[0].y, wt, 1);
    app.hit_tab_scripts = Rect::new(partes[0].x + 2 + wt, partes[0].y, ws, 1);

    let tab_line = Line::from(vec![
        Span::raw(" "),
        Span::styled(
            lbl_tablas,
            if t_act {
                Style::default()
                    .fg(p.acento_oscuro)
                    .bg(p.acento)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(p.tenue).bg(p.panel)
            },
        ),
        Span::raw(" "),
        Span::styled(
            lbl_scripts,
            if !t_act {
                Style::default()
                    .fg(p.acento_oscuro)
                    .bg(p.acento)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(p.tenue).bg(p.panel)
            },
        ),
    ]);
    f.render_widget(Paragraph::new(tab_line), partes[0]);

    let fil_placeholder = if t_act {
        " ⌕ Filtrar tablas (/)"
    } else {
        " ⌕ Filtrar scripts (/)"
    };
    let fil_txt = if app.modo == Modo::FiltrarTablas {
        format!(" / {}▍", app.filtro_tablas)
    } else if app.filtro_tablas.is_empty() {
        fil_placeholder.into()
    } else {
        format!(" ⌕ {}", app.filtro_tablas)
    };
    f.render_widget(
        Paragraph::new(Span::styled(
            fil_txt,
            Style::default().fg(if app.modo == Modo::FiltrarTablas {
                p.acento
            } else {
                p.tenue
            }),
        )),
        partes[1],
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(partes[2].width as usize),
            Style::default().fg(p.borde),
        )),
        partes[2],
    );

    if app.vista_sidebar == VistaSidebar::Scripts {
        dibujar_lista_scripts(f, app, partes[3], p);
        return;
    }

    let vis: Vec<(usize, crate::tipos::ObjetoDb)> = app
        .objetos_filtrados()
        .into_iter()
        .map(|(i, o)| (i, o.clone()))
        .collect();

    let mut y = partes[3].y;
    let max_y = partes[3].y + partes[3].height;
    let w = partes[3].width as usize;

    let mut sep_tablas = false;
    let mut sep_vistas = false;

    for (pos, (_, obj)) in vis.iter().enumerate() {
        if y >= max_y {
            break;
        }
        if obj.tipo == TipoObjeto::Tabla && !sep_tablas {
            sep_tablas = true;
            f.render_widget(
                Paragraph::new(Span::styled(
                    " TABLAS",
                    Style::default().fg(p.tenue).add_modifier(Modifier::BOLD),
                )),
                Rect::new(partes[3].x, y, partes[3].width, 1),
            );
            y += 1;
        } else if obj.tipo == TipoObjeto::Vista && !sep_vistas {
            sep_vistas = true;
            if y + 1 < max_y {
                y += 1;
                f.render_widget(
                    Paragraph::new(Span::styled(
                        " VISTAS",
                        Style::default().fg(p.tenue).add_modifier(Modifier::BOLD),
                    )),
                    Rect::new(partes[3].x, y, partes[3].width, 1),
                );
                y += 1;
            }
        }
        if y >= max_y {
            break;
        }
        let sel = pos == app.sel_objeto;
        let cargada = app
            .tabla_cargada
            .as_ref()
            .map(|t| t.nombre == obj.nombre)
            .unwrap_or(false);
        let bg = if sel { p.sel } else { p.sidebar };
        let rect = Rect::new(partes[3].x, y, partes[3].width, 1);
        app.hits_objetos.push(HitObj { rect, idx: pos });

        let ico = if obj.tipo == TipoObjeto::Vista { "◈" } else { "▤" };
        let ico_col = if obj.tipo == TipoObjeto::Vista { p.morado } else { p.azul };
        let cnt = obj
            .filas_est
            .map(|n| format!("{n} "))
            .unwrap_or_default();
        let max_n = w.saturating_sub(5 + cnt.width());
        let nom = recortar(&obj.nombre, max_n);
        let pad = w.saturating_sub(4 + nom.width() + cnt.width());

        let linea = Line::from(vec![
            Span::styled(
                if cargada { "▌" } else { " " },
                Style::default().fg(p.acento).bg(bg),
            ),
            Span::styled(format!(" {ico} "), Style::default().fg(ico_col).bg(bg)),
            Span::styled(
                nom,
                Style::default()
                    .fg(if sel || cargada { p.texto } else { p.tenue })
                    .bg(bg)
                    .add_modifier(if sel || cargada { Modifier::BOLD } else { Modifier::empty() }),
            ),
            Span::styled(" ".repeat(pad), Style::default().bg(bg)),
            Span::styled(cnt, Style::default().fg(p.tenue).bg(bg)),
        ]);
        f.render_widget(Paragraph::new(linea), rect);
        y += 1;
    }
}

fn dibujar_lista_scripts(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let vis: Vec<(usize, crate::tipos::ScriptSql)> = app
        .scripts_filtrados()
        .into_iter()
        .map(|(i, s)| (i, s.clone()))
        .collect();

    if vis.is_empty() {
        let dir_lbl = app.scripts_dir.to_string_lossy().to_string();
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  Sin scripts .sql aún.",
                    Style::default().fg(p.tenue),
                )),
                Line::from(Span::styled(
                    "  [n] Crear script nuevo",
                    Style::default().fg(p.acento),
                )),
                Line::from(Span::styled(
                    "  [^S] Guardar SQL actual",
                    Style::default().fg(p.acento),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {}", recortar(&dir_lbl, area.width.saturating_sub(3) as usize)),
                    Style::default().fg(p.borde),
                )),
            ]),
            area,
        );
        return;
    }

    enum FilaSc {
        Vacio,
        Carpeta(String),
        Item(usize),
    }
    let mut filas = Vec::new();
    let mut carp_act = String::new();
    let mut fila_sel = 0usize;
    for (pos, (_, sc)) in vis.iter().enumerate() {
        if sc.carpeta != carp_act {
            if !carp_act.is_empty() {
                filas.push(FilaSc::Vacio);
            }
            carp_act = sc.carpeta.clone();
            filas.push(FilaSc::Carpeta(carp_act.clone()));
        }
        if pos == app.sel_script {
            fila_sel = filas.len();
        }
        filas.push(FilaSc::Item(pos));
    }

    let alto = area.height.saturating_sub(1) as usize;
    let offset = if fila_sel + 2 > alto && alto > 0 {
        (fila_sel + 2 - alto).min(filas.len().saturating_sub(alto))
    } else {
        0
    };

    let mut y = area.y;
    let max_y = area.y + area.height.saturating_sub(1);
    let w = area.width as usize;

    for fila in filas.into_iter().skip(offset).take(alto) {
        if y >= max_y {
            break;
        }
        match fila {
            FilaSc::Vacio => {}
            FilaSc::Carpeta(c) => {
                f.render_widget(
                    Paragraph::new(Span::styled(
                        format!(" ▾ {}", recortar(&c, w.saturating_sub(4))),
                        Style::default().fg(p.tenue).add_modifier(Modifier::BOLD),
                    )),
                    Rect::new(area.x, y, area.width, 1),
                );
            }
            FilaSc::Item(pos) => {
                let sc = &vis[pos].1;
                let sel = pos == app.sel_script;
                let activo = app.script_activo.as_ref() == Some(&sc.ruta);
                let bg = if sel { p.sel } else { p.sidebar };
                let rect = Rect::new(area.x, y, area.width, 1);
                app.hits_scripts.push(HitObj { rect, idx: pos });

                let nom = recortar(&sc.nombre, w.saturating_sub(5));
                let pad = w.saturating_sub(4 + nom.width());
                f.render_widget(
                    Paragraph::new(Line::from(vec![
                        Span::styled(
                            if activo { "▌" } else { " " },
                            Style::default().fg(p.acento).bg(bg),
                        ),
                        Span::styled(" ❖ ", Style::default().fg(p.aviso).bg(bg)),
                        Span::styled(
                            nom,
                            Style::default()
                                .fg(if sel || activo { p.texto } else { p.tenue })
                                .bg(bg)
                                .add_modifier(if sel || activo {
                                    Modifier::BOLD
                                } else {
                                    Modifier::empty()
                                }),
                        ),
                        Span::styled(" ".repeat(pad), Style::default().bg(bg)),
                    ])),
                    rect,
                );
            }
        }
        y += 1;
    }

    // Pie de ayuda rápido en Scripts
    if area.height >= 2 {
        f.render_widget(
            Paragraph::new(Span::styled(
                " [n] Nuevo [r] Ren [d] Del",
                Style::default().fg(p.borde),
            )),
            Rect::new(area.x, area.y + area.height - 1, area.width, 1),
        );
    }
}

fn dibujar_editor_sql(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    app.area_sql = area;
    let editando = app.modo == Modo::EditarSql;
    let enf = app.foco == PanelFoco::EditorSql || editando;

    let nombre_sc = app.nombre_script_activo();
    let mod_ind = if app.sql_modificado { " ●" } else { "" };
    let titulo = if editando {
        match nombre_sc {
            Some(n) => format!(" Editor SQL · {n}{mod_ind} · ^S Guardar · F5 Ejecutar · Esc Salir "),
            None => format!(" Editor SQL{mod_ind} · ^S Guardar .sql · F5 Ejecutar · Esc Salir "),
        }
    } else {
        match nombre_sc {
            Some(n) => format!(" SQL · {n}{mod_ind} · [i] Editar · [^S] Guardar · [F5] Ejecutar "),
            None => " Consulta SQL · [i] Editar · [^S] Guardar .sql · [F5] Ejecutar · [e] $EDITOR ".into(),
        }
    };

    let bloque = Block::default()
        .title(titulo)
        .title_style(
            Style::default()
                .fg(if editando {
                    p.exito
                } else if enf {
                    p.acento
                } else {
                    p.tenue
                })
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if editando {
            p.exito
        } else if enf {
            p.borde_activo
        } else {
            p.borde
        }))
        .style(Style::default().bg(p.canvas).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    app.hit_ejecutar = Rect::new(
        area.x + area.width.saturating_sub(17),
        area.y,
        15,
        1,
    );

    let alto = inner.height as usize;
    if editando {
        if app.sql_linea < app.sql_scroll {
            app.sql_scroll = app.sql_linea;
        } else if app.sql_linea >= app.sql_scroll + alto {
            app.sql_scroll = app.sql_linea + 1 - alto;
        }
    }

    let mut lineas = Vec::new();
    for (i, txt) in app.sql_lineas.iter().enumerate().skip(app.sql_scroll).take(alto) {
        let es_cur = editando && i == app.sql_linea;
        let bg = if es_cur { p.panel } else { p.canvas };
        let mut sp = vec![Span::styled(
            format!("{:>3} ", i + 1),
            Style::default().fg(if es_cur { p.acento } else { p.borde }).bg(bg),
        )];
        sp.extend(resaltar_sql_linea(txt, p, bg));
        lineas.push(Line::from(sp));
    }
    f.render_widget(Paragraph::new(lineas), inner);

    if editando {
        let pref_w: usize = app
            .sql_lineas
            .get(app.sql_linea)
            .map(|l| l.chars().take(app.sql_col).collect::<String>().width())
            .unwrap_or(0);
        let cx = inner.x + 4 + (pref_w as u16).min(inner.width.saturating_sub(5));
        let cy = inner.y + (app.sql_linea - app.sql_scroll) as u16;
        if cy < inner.y + inner.height {
            f.set_cursor_position((cx, cy));
        }
    }
}

fn dibujar_resultados(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    app.area_res = area;
    app.hits_tabs.clear();
    let enf = app.foco == PanelFoco::Resultados;

    let titulo = if app.zoom_resultados {
        " Resultados · Pantalla completa [z] "
    } else {
        " Resultados "
    };
    let bloque = Block::default()
        .title(titulo)
        .title_style(
            Style::default()
                .fg(if enf { p.acento } else { p.tenue })
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if enf { p.borde_activo } else { p.borde }))
        .style(Style::default().bg(p.canvas).fg(p.texto));
    let inner = bloque.inner(area);
    f.render_widget(bloque, area);

    let partes = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1), Constraint::Min(3)])
        .split(inner);

    let n_filas = app.resultado.as_ref().map(|r| r.filas.len()).unwrap_or(0);
    let tabs = [
        (TabResultado::Datos, format!(" 1 Datos ({n_filas}) ")),
        (TabResultado::Estructura, format!(" 2 Estructura ({}) ", app.estructura.len())),
        (TabResultado::Ddl, " 3 DDL ".to_string()),
        (TabResultado::Historial, format!(" 4 Historial ({}) ", app.historial.len())),
    ];
    let mut tab_sp = vec![Span::raw(" ")];
    let mut tx = partes[0].x + 1;
    for (tab, lbl) in tabs {
        let act = app.tab_res == tab;
        let wl = lbl.width() as u16;
        app.hits_tabs.push((Rect::new(tx, partes[0].y, wl, 1), tab));
        tx += wl + 1;
        tab_sp.push(Span::styled(
            lbl,
            if act {
                Style::default()
                    .fg(p.acento_oscuro)
                    .bg(p.acento)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(p.tenue).bg(p.panel)
            },
        ));
        tab_sp.push(Span::raw(" "));
    }

    let mut meta = Vec::new();
    if let Some(res) = &app.resultado {
        if res.error.is_some() {
            meta.push(Span::styled(
                " ERROR SQL ",
                Style::default()
                    .fg(p.acento_oscuro)
                    .bg(p.peligro)
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            meta.push(Span::styled(
                format!(
                    "{} filas · {} ms · Pág. {} ",
                    res.filas.len(),
                    res.duracion_ms,
                    app.pagina + 1
                ),
                Style::default().fg(p.tenue),
            ));
        }
    }

    let top_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(40), Constraint::Length(34)])
        .split(partes[0]);
    f.render_widget(Paragraph::new(Line::from(tab_sp)), top_cols[0]);
    f.render_widget(
        Paragraph::new(Line::from(meta)).alignment(Alignment::Right),
        top_cols[1],
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(partes[1].width as usize),
            Style::default().fg(p.borde),
        )),
        partes[1],
    );

    match app.tab_res {
        TabResultado::Datos => dibujar_grid_datos(f, app, partes[2], p),
        TabResultado::Estructura => dibujar_estructura(f, app, partes[2], p),
        TabResultado::Ddl => dibujar_ddl(f, app, partes[2], p),
        TabResultado::Historial => dibujar_historial(f, app, partes[2], p),
    }
}

fn dibujar_grid_datos(f: &mut Frame, app: &mut App, area: Rect, p: &Paleta) {
    let Some(res) = &app.resultado else {
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  Selecciona una tabla o pulsa F5 para ejecutar una consulta SQL.",
                    Style::default().fg(p.tenue),
                )),
            ]),
            area,
        );
        return;
    };

    if let Some(err) = &res.error {
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("  ✖ {err}"),
                    Style::default().fg(p.peligro).add_modifier(Modifier::BOLD),
                )),
            ]),
            area,
        );
        return;
    }

    if res.columnas.is_empty() {
        let msg = res.mensaje.as_deref().unwrap_or("Sin resultados");
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(format!("  ✔ {msg}"), Style::default().fg(p.exito))),
            ]),
            area,
        );
        return;
    }

    let n_cols = res.columnas.len();
    let mut anchos: Vec<usize> = vec![0; n_cols];
    for (c, nombre) in res.columnas.iter().enumerate() {
        let mut w = nombre.width() + 2;
        for f_row in res.filas.iter().take(60) {
            if let Some(v) = f_row.get(c) {
                w = w.max(v.width().min(28));
            }
        }
        anchos[c] = w.clamp(6, 28);
    }

    if app.grid_col < app.grid_scroll_x {
        app.grid_scroll_x = app.grid_col;
    }
    let avail = area.width.saturating_sub(6) as usize;
    while app.grid_scroll_x < app.grid_col {
        let suma: usize = anchos[app.grid_scroll_x..=app.grid_col]
            .iter()
            .map(|w| w + 3)
            .sum();
        if suma <= avail {
            break;
        }
        app.grid_scroll_x += 1;
    }

    let mut cols_vis = Vec::new();
    let mut acc = 0usize;
    for c in app.grid_scroll_x..n_cols {
        let need = anchos[c] + 3;
        if !cols_vis.is_empty() && acc + need > avail {
            break;
        }
        cols_vis.push(c);
        acc += need;
    }

    let alto_datos = area.height.saturating_sub(2) as usize;
    if app.grid_fila < app.grid_scroll_y {
        app.grid_scroll_y = app.grid_fila;
    } else if alto_datos > 0 && app.grid_fila >= app.grid_scroll_y + alto_datos {
        app.grid_scroll_y = app.grid_fila + 1 - alto_datos;
    }

    // Cabecera
    let mut hdr_sp = vec![Span::styled(
        "  #  ",
        Style::default().fg(p.tenue).bg(p.panel).add_modifier(Modifier::BOLD),
    )];
    let mut sep_sp = vec![Span::styled("─────", Style::default().fg(p.borde))];
    for &c in &cols_vis {
        let w = anchos[c];
        let mut lbl = res.columnas[c].clone();
        if let Some((oc, asc)) = app.ordenar_col {
            if oc == c {
                lbl.push_str(if asc { " ▲" } else { " ▼" });
            }
        }
        let s = recortar(&lbl, w);
        let pad = w.saturating_sub(s.width());
        let act_c = c == app.grid_col && app.foco == PanelFoco::Resultados;
        hdr_sp.push(Span::styled("│ ", Style::default().fg(p.borde).bg(p.panel)));
        hdr_sp.push(Span::styled(
            s,
            Style::default()
                .fg(if act_c { p.acento } else { p.azul })
                .bg(p.panel)
                .add_modifier(Modifier::BOLD),
        ));
        hdr_sp.push(Span::styled(format!("{} ", " ".repeat(pad)), Style::default().bg(p.panel)));
        sep_sp.push(Span::styled("┼", Style::default().fg(p.borde)));
        sep_sp.push(Span::styled("─".repeat(w + 2), Style::default().fg(p.borde)));
    }

    let mut lineas = vec![Line::from(hdr_sp), Line::from(sep_sp)];
    for (r_idx, fila) in res
        .filas
        .iter()
        .enumerate()
        .skip(app.grid_scroll_y)
        .take(alto_datos)
    {
        let es_fila = r_idx == app.grid_fila && app.foco == PanelFoco::Resultados;
        let bg_base = if es_fila {
            p.sel
        } else if r_idx % 2 == 1 {
            p.fila_alt
        } else {
            p.canvas
        };
        let mut sp = vec![Span::styled(
            format!("{:>4} ", r_idx + 1),
            Style::default()
                .fg(if es_fila { p.acento } else { p.tenue })
                .bg(bg_base),
        )];
        for &c in &cols_vis {
            let w = anchos[c];
            let raw = fila.get(c).map(|s| s.as_str()).unwrap_or("");
            let es_celda = es_fila && c == app.grid_col;
            let bg = if es_celda { p.acento } else { bg_base };
            let es_null = raw == "NULL";
            let es_num = !es_null && raw.parse::<f64>().is_ok();
            let txt = recortar(raw, w);
            let pad = w.saturating_sub(txt.width());
            let fg = if es_celda {
                p.acento_oscuro
            } else if es_null {
                p.tenue
            } else if es_num {
                p.aviso
            } else {
                p.texto
            };
            let st = Style::default()
                .fg(fg)
                .bg(bg)
                .add_modifier(if es_celda {
                    Modifier::BOLD
                } else if es_null {
                    Modifier::ITALIC
                } else {
                    Modifier::empty()
                });

            sp.push(Span::styled("│", Style::default().fg(p.borde).bg(bg_base)));
            if es_num {
                sp.push(Span::styled(format!(" {}", " ".repeat(pad)), st));
                sp.push(Span::styled(format!("{txt} "), st));
            } else {
                sp.push(Span::styled(format!(" {txt}"), st));
                sp.push(Span::styled(format!("{} ", " ".repeat(pad)), st));
            }
        }
        lineas.push(Line::from(sp));
    }

    f.render_widget(Paragraph::new(lineas), area);
}

fn dibujar_estructura(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    if app.estructura.is_empty() {
        f.render_widget(
            Paragraph::new(Span::styled(
                "  Selecciona una tabla para inspeccionar sus columnas.",
                Style::default().fg(p.tenue),
            )),
            area,
        );
        return;
    }
    let mut lineas = vec![
        Line::from(vec![
            Span::styled("  PK ", Style::default().fg(p.tenue).bg(p.panel).add_modifier(Modifier::BOLD)),
            Span::styled("│ ", Style::default().fg(p.borde).bg(p.panel)),
            Span::styled(format!("{:<24}", "COLUMNA"), Style::default().fg(p.azul).bg(p.panel).add_modifier(Modifier::BOLD)),
            Span::styled("│ ", Style::default().fg(p.borde).bg(p.panel)),
            Span::styled(format!("{:<18}", "TIPO"), Style::default().fg(p.azul).bg(p.panel).add_modifier(Modifier::BOLD)),
            Span::styled("│ ", Style::default().fg(p.borde).bg(p.panel)),
            Span::styled(format!("{:<10}", "NULL"), Style::default().fg(p.azul).bg(p.panel).add_modifier(Modifier::BOLD)),
            Span::styled("│ ", Style::default().fg(p.borde).bg(p.panel)),
            Span::styled("POR DEFECTO", Style::default().fg(p.azul).bg(p.panel).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(Span::styled("─".repeat(area.width as usize), Style::default().fg(p.borde))),
    ];
    for (i, c) in app.estructura.iter().enumerate() {
        let sel = i == app.grid_fila && app.foco == PanelFoco::Resultados;
        let bg = if sel { p.sel } else { p.canvas };
        lineas.push(Line::from(vec![
            Span::styled(
                if c.pk { "  ★  " } else { "     " },
                Style::default().fg(p.aviso).bg(bg),
            ),
            Span::styled("│ ", Style::default().fg(p.borde).bg(bg)),
            Span::styled(
                format!("{:<24}", recortar(&c.nombre, 23)),
                Style::default().fg(p.texto).bg(bg).add_modifier(if c.pk { Modifier::BOLD } else { Modifier::empty() }),
            ),
            Span::styled("│ ", Style::default().fg(p.borde).bg(bg)),
            Span::styled(
                format!("{:<18}", recortar(&c.tipo, 17)),
                Style::default().fg(p.morado).bg(bg),
            ),
            Span::styled("│ ", Style::default().fg(p.borde).bg(bg)),
            Span::styled(
                format!("{:<10}", if c.nullable { "SÍ" } else { "NOT NULL" }),
                Style::default().fg(if c.nullable { p.tenue } else { p.exito }).bg(bg),
            ),
            Span::styled("│ ", Style::default().fg(p.borde).bg(bg)),
            Span::styled(c.defecto.clone(), Style::default().fg(p.aviso).bg(bg)),
        ]));
    }
    f.render_widget(Paragraph::new(lineas), area);
}

fn dibujar_ddl(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let mut lineas = Vec::new();
    for (i, l) in app.ddl_actual.lines().enumerate() {
        let mut sp = vec![Span::styled(format!("{:>3} ", i + 1), Style::default().fg(p.borde))];
        sp.extend(resaltar_sql_linea(l, p, p.canvas));
        lineas.push(Line::from(sp));
    }
    f.render_widget(Paragraph::new(lineas), area);
}

fn dibujar_historial(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let mut lineas = Vec::new();
    for (i, h) in app.historial.iter().take(area.height as usize).enumerate() {
        let sel = i == app.grid_fila && app.foco == PanelFoco::Resultados;
        let bg = if sel { p.sel } else { p.canvas };
        lineas.push(Line::from(vec![
            Span::styled(
                if h.ok { " ✔ " } else { " ✖ " },
                Style::default().fg(if h.ok { p.exito } else { p.peligro }).bg(bg),
            ),
            Span::styled(format!("{} ", h.hora), Style::default().fg(p.tenue).bg(bg)),
            Span::styled(format!("{:>3}ms ", h.duracion_ms), Style::default().fg(p.aviso).bg(bg)),
            Span::styled(format!("{:>4}f ", h.filas), Style::default().fg(p.azul).bg(bg)),
            Span::styled(
                recortar(&h.sql, (area.width as usize).saturating_sub(28)),
                Style::default().fg(p.texto).bg(bg),
            ),
        ]));
    }
    f.render_widget(Paragraph::new(lineas), area);
}

fn dibujar_barra_inferior(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let st = Style::default().bg(p.sidebar).fg(p.tenue);
    let items: &[(&str, &str)] = match app.modo {
        Modo::EditarSql => &[("F5/^⏎", "Ejecutar"), ("^S", "Guardar .sql"), ("^E", "$EDITOR"), ("^U", "Limpiar"), ("Esc", "Salir editor")],
        Modo::FiltrarTablas => &[("⏎", "Aceptar"), ("Esc", "Limpiar")],
        _ => &[
            ("F5", "Ejecutar"),
            ("S", "Scripts"),
            ("^S", "Guardar"),
            ("i/e", "SQL"),
            ("1-4", "Vistas"),
            ("x", "Export"),
            ("z", "Zoom"),
            ("^R", "Lect."),
            ("F3", "Conex."),
            ("F2", "Tema"),
            ("?", "Ayuda"),
            ("q", "Salir"),
        ],
    };

    let mut spans = vec![Span::styled(" ", st)];
    for (i, (k, d)) in items.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" · ", Style::default().fg(p.borde).bg(p.sidebar)));
        }
        spans.push(Span::styled(
            *k,
            Style::default()
                .fg(p.acento)
                .bg(p.sidebar)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(format!(" {d}"), st));
    }
    f.render_widget(Paragraph::new(Line::from(spans)).style(st), area);
}

fn dibujar_modal_conexiones(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 72.min(area.width.saturating_sub(4)), 16);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(" Gestor de Conexiones (SQLite · PostgreSQL · MySQL) ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let mut lineas = Vec::new();
    if app.config.conexiones.is_empty() {
        lineas.push(Line::from(""));
        lineas.push(Line::from(Span::styled(
            "  Aún no tienes conexiones guardadas.",
            Style::default().fg(p.tenue),
        )));
        lineas.push(Line::from(Span::styled(
            "  Pulsa [n] para añadir una conexión SQLite, PostgreSQL o MySQL.",
            Style::default().fg(p.texto),
        )));
    } else {
        for (i, c) in app.config.conexiones.iter().enumerate() {
            let sel = i == app.sel_conexion;
            let bg = if sel { p.sel } else { p.panel };
            lineas.push(Line::from(vec![
                Span::styled(if sel { " ▸ " } else { "   " }, Style::default().fg(p.acento).bg(bg)),
                Span::styled(
                    format!("[{:<6}] ", c.motor.corto()),
                    Style::default().fg(p.azul).bg(bg).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{}  ", c.nombre), Style::default().fg(p.texto).bg(bg)),
                Span::styled(recortar(&c.url, 32), Style::default().fg(p.tenue).bg(bg)),
            ]));
        }
    }
    lineas.push(Line::from(""));
    lineas.push(Line::from(Span::styled(
        "  [n] Nueva conexión  ·  [⏎] Conectar  ·  [d] Eliminar  ·  [Esc] Cerrar",
        Style::default().fg(p.tenue),
    )));
    f.render_widget(Paragraph::new(lineas), inner);
}

fn dibujar_modal_nueva_conexion(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 72.min(area.width.saturating_sub(4)), 13);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(" Nueva conexión ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let c0 = if app.form_campo == 0 { "▍" } else { "" };
    let c2 = if app.form_campo == 2 { "▍" } else { "" };
    let lineas = vec![
        Line::from(Span::styled("  Nombre:", Style::default().fg(p.tenue))),
        Line::from(Span::styled(
            format!("  {}{c0}", app.form_nombre),
            Style::default().fg(if app.form_campo == 0 { p.acento } else { p.texto }).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Motor (←/→): ", Style::default().fg(p.tenue)),
            Span::styled(
                format!(" {} ", app.form_motor.nombre()),
                Style::default()
                    .fg(p.acento_oscuro)
                    .bg(if app.form_campo == 1 { p.acento } else { p.azul })
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled("  Ruta SQLite o URL (postgres:// / mysql://):", Style::default().fg(p.tenue))),
        Line::from(Span::styled(
            format!("  {}{c2}", app.form_url),
            Style::default().fg(if app.form_campo == 2 { p.acento } else { p.texto }).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  [Tab] Siguiente campo   ·   [⏎] Guardar y conectar   ·   [Esc] Volver",
            Style::default().fg(p.tenue),
        )),
    ];
    f.render_widget(Paragraph::new(lineas), inner);
}

fn dibujar_modal_celda(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let Some((col, val)) = app.valor_celda_actual() else {
        return;
    };
    let r = centrar_rect(area, 70.min(area.width.saturating_sub(4)), 12);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(format!(" Celda: {col} "))
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let mut lineas = vec![Line::from("")];
    for l in val.lines().take(7) {
        lineas.push(Line::from(Span::styled(format!("  {l}"), Style::default().fg(p.texto))));
    }
    lineas.push(Line::from(""));
    lineas.push(Line::from(Span::styled(
        "  [y] Copiar valor   ·   [Esc / ⏎] Cerrar",
        Style::default().fg(p.tenue),
    )));
    f.render_widget(Paragraph::new(lineas), inner);
}

fn dibujar_modal_exportar(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 64.min(area.width.saturating_sub(4)), 9);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(" Exportar resultados ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let fmt = if app.export_json { "JSON" } else { "CSV" };
    let lineas = vec![
        Line::from(vec![
            Span::styled("  Formato [Tab]: ", Style::default().fg(p.tenue)),
            Span::styled(
                format!(" {fmt} "),
                Style::default().fg(p.acento_oscuro).bg(p.exito).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled("  Archivo destino:", Style::default().fg(p.tenue))),
        Line::from(Span::styled(
            format!("  {}▍", app.export_ruta),
            Style::default().fg(p.texto).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  [⏎] Exportar   ·   [Esc] Cancelar",
            Style::default().fg(p.tenue),
        )),
    ];
    f.render_widget(Paragraph::new(lineas), inner);
}

fn dibujar_modal_guardar_script(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 68.min(area.width.saturating_sub(4)), 11);
    f.render_widget(Clear, r);
    let tit = if app.modal_es_nuevo {
        " Nuevo script .sql "
    } else {
        " Guardar consulta como .sql "
    };
    let bloque = Block::default()
        .title(tit)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let zonas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(1), Constraint::Length(1)])
        .split(inner);

    let c0 = if app.modal_script_campo == 0 { "▍" } else { "" };
    let c1 = if app.modal_script_campo == 1 { "▍" } else { "" };
    let lineas = vec![
        Line::from(Span::styled("  Nombre del archivo (.sql):", Style::default().fg(p.tenue))),
        Line::from(Span::styled(
            format!("  {}{c0}", app.modal_script_nombre),
            Style::default()
                .fg(if app.modal_script_campo == 0 { p.acento } else { p.texto })
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("  Carpeta / Proyecto (dentro de {}):", app.scripts_dir.display()),
            Style::default().fg(p.tenue),
        )),
        Line::from(Span::styled(
            format!("  {}{c1}", app.modal_script_carpeta),
            Style::default()
                .fg(if app.modal_script_campo == 1 { p.acento } else { p.texto })
                .add_modifier(Modifier::BOLD),
        )),
    ];
    f.render_widget(Paragraph::new(lineas), zonas[0]);
    f.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(zonas[1].width as usize),
            Style::default().fg(p.borde),
        )),
        zonas[1],
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            "  [Tab] Campo · [^U] Limpiar · [⏎] Guardar · [Esc] Cancelar",
            Style::default().fg(p.tenue),
        )),
        zonas[2],
    );
}

fn dibujar_modal_renombrar_script(f: &mut Frame, app: &App, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 62.min(area.width.saturating_sub(4)), 7);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(" Renombrar script .sql ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let lineas = vec![
        Line::from(Span::styled("  Nuevo nombre (.sql):", Style::default().fg(p.tenue))),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}▍", app.modal_script_nombre),
            Style::default().fg(p.texto).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  [⏎] Confirmar   ·   [Esc] Cancelar",
            Style::default().fg(p.tenue),
        )),
    ];
    f.render_widget(Paragraph::new(lineas), inner);
}

fn dibujar_modal_ayuda(f: &mut Frame, area: Rect, p: &Paleta) {
    let r = centrar_rect(area, 82.min(area.width.saturating_sub(4)), 21);
    f.render_widget(Clear, r);
    let bloque = Block::default()
        .title(" Atajos de termi-db ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.acento))
        .style(Style::default().bg(p.panel).fg(p.texto));
    let inner = bloque.inner(r);
    f.render_widget(bloque, r);

    let atajos = [
        ("F5 / Ctrl+Enter", "Ejecutar la consulta SQL actual"),
        ("S  |  Ctrl+S", "Alternar Tablas / Scripts .sql  |  Guardar script .sql"),
        ("n / r / d (Scripts)", "Nuevo script .sql / Renombrar / Enviar a Papelera"),
        ("i / e", "Editar SQL integrado / Abrir archivo .sql en $EDITOR"),
        ("Tab / Shift+Tab", "Alternar foco entre Explorador, SQL y Resultados"),
        ("1 / 2 / 3 / 4", "Pestañas: Datos, Estructura, DDL e Historial"),
        ("← / → / ↑ / ↓", "Navegar celdas en el grid de datos o tablas"),
        ("Enter (en celda)", "Inspeccionar valor completo de la celda"),
        ("o / [ / ]", "Ordenar por columna actual / Página anterior-siguiente"),
        ("y / Ctrl+Y", "Copiar celda / Copiar fila completa como JSON"),
        ("x", "Exportar resultados a CSV o JSON"),
        ("Ctrl+R", "Alternar modo SOLO LECTURA / ESCRITURA"),
        ("F3 / R / /", "Gestor de conexiones / Recargar esquema / Filtrar tablas"),
        ("z / Ctrl+L", "Zoom en resultados / Ocultar panel Explorador"),
        ("F2 / ? / q", "Cambiar tema (5 temas) / Ayuda / Salir"),
    ];
    let mut lineas = Vec::new();
    for (k, d) in atajos {
        lineas.push(Line::from(vec![
            Span::styled(
                format!("  {k:<21}"),
                Style::default().fg(p.acento).add_modifier(Modifier::BOLD),
            ),
            Span::styled(d, Style::default().fg(p.texto)),
        ]));
    }
    lineas.push(Line::from(""));
    lineas.push(Line::from(Span::styled(
        "  Pulsa Esc o Enter para cerrar",
        Style::default().fg(p.tenue),
    )));
    f.render_widget(Paragraph::new(lineas), inner);
}

fn resaltar_sql_linea(linea: &str, p: &Paleta, bg: ratatui::style::Color) -> Vec<Span<'static>> {
    let trimmed = linea.trim_start();
    if trimmed.starts_with("--") {
        return vec![Span::styled(
            linea.to_string(),
            Style::default().fg(p.tenue).bg(bg).add_modifier(Modifier::ITALIC),
        )];
    }

    const KW: &[&str] = &[
        "SELECT", "FROM", "WHERE", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "ON", "AS",
        "GROUP", "BY", "ORDER", "ASC", "DESC", "LIMIT", "OFFSET", "HAVING", "INSERT", "INTO",
        "VALUES", "UPDATE", "SET", "DELETE", "CREATE", "TABLE", "VIEW", "INDEX", "PRIMARY",
        "KEY", "NOT", "NULL", "DEFAULT", "UNIQUE", "REFERENCES", "AND", "OR", "IN", "LIKE",
        "COUNT", "SUM", "AVG", "MIN", "MAX", "ROUND", "COALESCE", "DISTINCT", "CASE", "WHEN",
        "THEN", "ELSE", "END", "PRAGMA", "EXPLAIN", "WITH", "UNION", "AUTOINCREMENT",
        "INTEGER", "TEXT", "REAL", "VARCHAR", "BIGINT", "BOOLEAN", "TIMESTAMP",
    ];

    let mut spans = Vec::new();
    let chars: Vec<char> = linea.chars().collect();
    let n = chars.len();
    let mut i = 0;

    while i < n {
        let c = chars[i];
        if c == '\'' {
            let start = i;
            i += 1;
            while i < n {
                if chars[i] == '\'' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let tok: String = chars[start..i].iter().collect();
            spans.push(Span::styled(tok, Style::default().fg(p.exito).bg(bg)));
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let tok: String = chars[start..i].iter().collect();
            spans.push(Span::styled(tok, Style::default().fg(p.aviso).bg(bg)));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let tok: String = chars[start..i].iter().collect();
            let up = tok.to_uppercase();
            if KW.contains(&up.as_str()) {
                spans.push(Span::styled(
                    tok,
                    Style::default().fg(p.azul).bg(bg).add_modifier(Modifier::BOLD),
                ));
            } else {
                spans.push(Span::styled(tok, Style::default().fg(p.texto).bg(bg)));
            }
            continue;
        }
        spans.push(Span::styled(c.to_string(), Style::default().fg(p.tenue).bg(bg)));
        i += 1;
    }
    spans
}

fn centrar_rect(area: Rect, w: u16, h: u16) -> Rect {
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    Rect::new(x, y, w.min(area.width), h.min(area.height))
}

fn recortar(s: &str, max_w: usize) -> String {
    if max_w == 0 {
        return String::new();
    }
    if s.width() <= max_w {
        return s.to_string();
    }
    let mut out = String::new();
    let mut w = 0;
    let lim = max_w.saturating_sub(1);
    for ch in s.chars() {
        let cw = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if w + cw > lim {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push('…');
    out
}
