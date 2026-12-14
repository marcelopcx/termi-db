use crate::tipos::{ColumnaEsquema, ConexionCfg, MotorDb, ObjetoDb, ResultadoSql, TipoObjeto};
use mysql::prelude::*;
use postgres::types::Type;
use rusqlite::types::ValueRef;
use std::time::Instant;

pub enum SesionDb {
    Sqlite(rusqlite::Connection),
    Postgres(postgres::Client),
    Mysql(mysql::PooledConn),
}

pub fn es_consulta_escritura(sql: &str) -> bool {
    let limpio = quitar_comentarios_inicio(sql).to_uppercase();
    let primera = limpio.split_whitespace().next().unwrap_or("");
    !matches!(
        primera,
        "SELECT" | "WITH" | "SHOW" | "DESCRIBE" | "DESC" | "EXPLAIN" | "PRAGMA" | "VALUES" | ""
    )
}

fn quitar_comentarios_inicio(s: &str) -> &str {
    let mut cur = s.trim_start();
    loop {
        if let Some(rest) = cur.strip_prefix("--") {
            if let Some(pos) = rest.find('\n') {
                cur = rest[pos + 1..].trim_start();
                continue;
            }
            return "";
        }
        if let Some(rest) = cur.strip_prefix("/*") {
            if let Some(pos) = rest.find("*/") {
                cur = rest[pos + 2..].trim_start();
                continue;
            }
            return "";
        }
        break;
    }
    cur
}

pub fn conectar(cfg: &ConexionCfg) -> Result<SesionDb, String> {
    match cfg.motor {
        MotorDb::Sqlite => {
            let conn = if cfg.url.trim() == ":memory:" {
                rusqlite::Connection::open_in_memory()
            } else {
                let ruta = expandir_tilde(cfg.url.trim());
                rusqlite::Connection::open(ruta)
            }
            .map_err(|e| format!("SQLite: {e}"))?;
            Ok(SesionDb::Sqlite(conn))
        }
        MotorDb::Postgres => {
            let url = cfg.url.trim();
            let usa_tls = url.contains("sslmode=require")
                || url.contains("sslmode=verify")
                || url.contains("supabase.co")
                || url.contains("neon.tech")
                || url.contains("amazonaws.com");
            if usa_tls {
                let tls = native_tls::TlsConnector::builder()
                    .danger_accept_invalid_certs(false)
                    .build()
                    .map_err(|e| format!("TLS: {e}"))?;
                let conn = postgres_native_tls::MakeTlsConnector::new(tls);
                let client = postgres::Client::connect(url, conn)
                    .map_err(|e| format!("PostgreSQL (TLS): {e}"))?;
                Ok(SesionDb::Postgres(client))
            } else {
                match postgres::Client::connect(url, postgres::NoTls) {
                    Ok(c) => Ok(SesionDb::Postgres(c)),
                    Err(e1) => {
                        let tls = native_tls::TlsConnector::new()
                            .map_err(|_| format!("PostgreSQL: {e1}"))?;
                        let conn = postgres_native_tls::MakeTlsConnector::new(tls);
                        let client = postgres::Client::connect(url, conn)
                            .map_err(|e2| format!("PostgreSQL: {e1} / TLS: {e2}"))?;
                        Ok(SesionDb::Postgres(client))
                    }
                }
            }
        }
        MotorDb::Mysql => {
            let opts = mysql::Opts::from_url(cfg.url.trim())
                .map_err(|e| format!("MySQL URL inválida: {e}"))?;
            let pool = mysql::Pool::new(opts).map_err(|e| format!("MySQL: {e}"))?;
            let conn = pool.get_conn().map_err(|e| format!("MySQL conexión: {e}"))?;
            Ok(SesionDb::Mysql(conn))
        }
    }
}

pub fn crear_demo_sqlite() -> Result<SesionDb, String> {
    let conn = rusqlite::Connection::open_in_memory().map_err(|e| e.to_string())?;
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;

        CREATE TABLE usuarios (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE,
            plan TEXT NOT NULL DEFAULT 'free',
            pais TEXT NOT NULL,
            activo INTEGER NOT NULL DEFAULT 1,
            creado_en TEXT NOT NULL
        );

        CREATE TABLE productos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            sku TEXT NOT NULL UNIQUE,
            nombre TEXT NOT NULL,
            categoria TEXT NOT NULL,
            precio REAL NOT NULL,
            stock INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE pedidos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            usuario_id INTEGER NOT NULL REFERENCES usuarios(id),
            estado TEXT NOT NULL,
            total REAL NOT NULL,
            items INTEGER NOT NULL,
            creado_en TEXT NOT NULL
        );

        CREATE TABLE resenas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            usuario_id INTEGER NOT NULL REFERENCES usuarios(id),
            puntaje INTEGER NOT NULL,
            comentario TEXT,
            creado_en TEXT NOT NULL
        );

        CREATE INDEX idx_pedidos_usuario ON pedidos(usuario_id);
        CREATE INDEX idx_pedidos_estado ON pedidos(estado);
        CREATE INDEX idx_productos_categoria ON productos(categoria);

        CREATE VIEW resumen_clientes AS
        SELECT
            u.id,
            u.nombre,
            u.plan,
            u.pais,
            COUNT(p.id) AS total_pedidos,
            ROUND(COALESCE(SUM(p.total), 0), 2) AS gasto_total
        FROM usuarios u
        LEFT JOIN pedidos p ON p.usuario_id = u.id
        GROUP BY u.id
        ORDER BY gasto_total DESC;

        INSERT INTO usuarios (nombre, email, plan, pais, activo, creado_en) VALUES
            ('Marcelo Perozo', 'marcelo@soyresponsable.dev', 'enterprise', 'VE', 1, '2026-01-12 09:15'),
            ('Valentina Rivas', 'valentina@estudio.co', 'pro', 'CO', 1, '2026-02-04 14:22'),
            ('Diego Mendoza', 'diego@nube.mx', 'pro', 'MX', 1, '2026-03-18 11:05'),
            ('Camila Soto', 'camila@labs.cl', 'free', 'CL', 1, '2026-05-09 17:40'),
            ('Andrés Salazar', 'andres@finanzas.es', 'enterprise', 'ES', 1, '2026-06-21 08:50'),
            ('Sofía Herrera', 'sofia@datos.ar', 'pro', 'AR', 0, '2026-07-14 19:10'),
            ('Mateo Vargas', 'mateo@dev.pe', 'free', 'PE', 1, '2026-09-02 12:33'),
            ('Lucía Morales', 'lucia@cloud.uy', 'pro', 'UY', 1, '2026-10-28 16:04');

        INSERT INTO productos (sku, nombre, categoria, precio, stock) VALUES
            ('TRM-001', 'Teclado Mecánico Low-Profile', 'Hardware', 149.00, 34),
            ('TRM-002', 'Monitor 4K IPS 27"', 'Hardware', 429.99, 12),
            ('TRM-003', 'Licencia Suite Pro Anual', 'Software', 79.00, 999),
            ('TRM-004', 'Hub USB-C Thunderbolt 4', 'Accesorios', 189.50, 21),
            ('TRM-005', 'Auriculares Estudio ANC', 'Audio', 259.00, 18),
            ('TRM-006', 'Soporte Aluminio Laptop', 'Accesorios', 54.00, 62),
            ('TRM-007', 'SSD NVMe 2TB Externo', 'Almacenamiento', 164.00, 27);

        INSERT INTO pedidos (usuario_id, estado, total, items, creado_en) VALUES
            (1, 'entregado', 578.99, 2, '2026-11-02 10:12'),
            (2, 'entregado', 259.00, 1, '2026-11-05 15:44'),
            (1, 'entregado', 243.50, 2, '2026-11-11 09:30'),
            (3, 'enviado', 429.99, 1, '2026-11-18 18:05'),
            (5, 'entregado', 842.00, 4, '2026-11-24 11:20'),
            (4, 'pendiente', 79.00, 1, '2026-12-01 13:55'),
            (8, 'enviado', 313.00, 2, '2026-12-06 16:40'),
            (2, 'pendiente', 164.00, 1, '2026-12-10 08:15'),
            (5, 'entregado', 149.00, 1, '2026-12-12 20:02');

        INSERT INTO resenas (producto_id, usuario_id, puntaje, comentario, creado_en) VALUES
            (1, 1, 5, 'Excelente tacto y muy silencioso para programar en terminal.', '2026-11-08'),
            (2, 3, 5, 'Texto nítido incluso con fuentes monoespaciadas pequeñas.', '2026-11-22'),
            (5, 2, 4, 'Muy buena cancelación de ruido; estuche algo grande.', '2026-11-12'),
            (3, 4, 5, NULL, '2026-12-03');
        "#,
    )
    .map_err(|e| e.to_string())?;
    Ok(SesionDb::Sqlite(conn))
}

pub fn listar_objetos(sesion: &mut SesionDb) -> Result<Vec<ObjetoDb>, String> {
    match sesion {
        SesionDb::Sqlite(conn) => {
            let mut stmt = conn
                .prepare(
                    "SELECT name, type FROM sqlite_master \
                     WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%' \
                     ORDER BY type ASC, name ASC",
                )
                .map_err(|e| e.to_string())?;
            let pares: Vec<(String, String)> = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();
            let mut out = Vec::new();
            for (nombre, tipo) in pares {
                let cnt: Option<i64> = conn
                    .query_row(
                        &format!("SELECT COUNT(*) FROM \"{}\"", nombre.replace('"', "\"\"")),
                        [],
                        |r| r.get(0),
                    )
                    .ok();
                out.push(ObjetoDb {
                    esquema: "main".into(),
                    nombre,
                    tipo: if tipo == "view" {
                        TipoObjeto::Vista
                    } else {
                        TipoObjeto::Tabla
                    },
                    filas_est: cnt,
                });
            }
            Ok(out)
        }
        SesionDb::Postgres(client) => {
            let rows = client
                .query(
                    "SELECT t.table_schema, t.table_name, t.table_type, \
                     COALESCE(c.reltuples::bigint, -1) \
                     FROM information_schema.tables t \
                     LEFT JOIN pg_namespace n ON n.nspname = t.table_schema \
                     LEFT JOIN pg_class c ON c.relnamespace = n.oid AND c.relname = t.table_name \
                     WHERE t.table_schema NOT IN ('pg_catalog', 'information_schema') \
                     ORDER BY t.table_type ASC, t.table_schema ASC, t.table_name ASC",
                    &[],
                )
                .map_err(|e| format!("PostgreSQL: {e}"))?;
            let mut out = Vec::new();
            for r in rows {
                let esquema: String = r.get(0);
                let nombre: String = r.get(1);
                let tt: String = r.get(2);
                let est: i64 = r.get(3);
                out.push(ObjetoDb {
                    esquema,
                    nombre,
                    tipo: if tt.contains("VIEW") {
                        TipoObjeto::Vista
                    } else {
                        TipoObjeto::Tabla
                    },
                    filas_est: if est >= 0 { Some(est) } else { None },
                });
            }
            Ok(out)
        }
        SesionDb::Mysql(conn) => {
            let rows: Vec<(String, String, String, Option<i64>)> = conn
                .query(
                    "SELECT TABLE_SCHEMA, TABLE_NAME, TABLE_TYPE, TABLE_ROWS \
                     FROM information_schema.TABLES \
                     WHERE TABLE_SCHEMA = DATABASE() \
                     ORDER BY TABLE_TYPE ASC, TABLE_NAME ASC",
                )
                .map_err(|e| format!("MySQL: {e}"))?;
            Ok(rows
                .into_iter()
                .map(|(esquema, nombre, tt, est)| ObjetoDb {
                    esquema,
                    nombre,
                    tipo: if tt.contains("VIEW") {
                        TipoObjeto::Vista
                    } else {
                        TipoObjeto::Tabla
                    },
                    filas_est: est,
                })
                .collect())
        }
    }
}

pub fn obtener_estructura(
    sesion: &mut SesionDb,
    obj: &ObjetoDb,
) -> Result<(Vec<ColumnaEsquema>, String), String> {
    match sesion {
        SesionDb::Sqlite(conn) => {
            let mut stmt = conn
                .prepare(&format!(
                    "PRAGMA table_info(\"{}\")",
                    obj.nombre.replace('"', "\"\"")
                ))
                .map_err(|e| e.to_string())?;
            let cols: Vec<ColumnaEsquema> = stmt
                .query_map([], |r| {
                    let nombre: String = r.get(1)?;
                    let tipo: String = r.get(2)?;
                    let notnull: i64 = r.get(3)?;
                    let def: Option<String> = r.get(4)?;
                    let pk: i64 = r.get(5)?;
                    Ok(ColumnaEsquema {
                        nombre,
                        tipo,
                        nullable: notnull == 0,
                        pk: pk > 0,
                        defecto: def.unwrap_or_default(),
                    })
                })
                .map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();

            let mut ddl = conn
                .query_row(
                    "SELECT COALESCE(sql, '') FROM sqlite_master WHERE name = ?1",
                    [&obj.nombre],
                    |r| r.get::<_, String>(0),
                )
                .unwrap_or_default();

            let mut idx_stmt = conn
                .prepare(
                    "SELECT sql FROM sqlite_master WHERE type = 'index' AND tbl_name = ?1 AND sql IS NOT NULL",
                )
                .ok();
            if let Some(st) = idx_stmt.as_mut() {
                let idxs: Vec<String> = st
                    .query_map([&obj.nombre], |r| r.get(0))
                    .ok()
                    .into_iter()
                    .flatten()
                    .filter_map(|r| r.ok())
                    .collect();
                if !idxs.is_empty() {
                    ddl.push_str("\n\n-- Índices\n");
                    for ix in idxs {
                        ddl.push_str(&ix);
                        ddl.push_str(";\n");
                    }
                }
            }
            Ok((cols, ddl))
        }
        SesionDb::Postgres(client) => {
            let rows = client
                .query(
                    "SELECT c.column_name, c.data_type, c.is_nullable, COALESCE(c.column_default, ''), \
                     EXISTS( \
                       SELECT 1 FROM information_schema.table_constraints tc \
                       JOIN information_schema.key_column_usage kcu \
                         ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema \
                       WHERE tc.constraint_type = 'PRIMARY KEY' \
                         AND tc.table_schema = c.table_schema \
                         AND tc.table_name = c.table_name \
                         AND kcu.column_name = c.column_name \
                     ) AS es_pk \
                     FROM information_schema.columns c \
                     WHERE c.table_schema = $1 AND c.table_name = $2 \
                     ORDER BY c.ordinal_position",
                    &[&obj.esquema, &obj.nombre],
                )
                .map_err(|e| format!("PostgreSQL: {e}"))?;
            let cols: Vec<ColumnaEsquema> = rows
                .into_iter()
                .map(|r| ColumnaEsquema {
                    nombre: r.get(0),
                    tipo: r.get(1),
                    nullable: r.get::<_, String>(2) == "YES",
                    defecto: r.get(3),
                    pk: r.get(4),
                })
                .collect();
            let mut ddl = format!("-- {}.{}\nCREATE TABLE {}.{} (\n", obj.esquema, obj.nombre, obj.esquema, obj.nombre);
            for (i, c) in cols.iter().enumerate() {
                let coma = if i + 1 < cols.len() { "," } else { "" };
                let nn = if c.nullable { "" } else { " NOT NULL" };
                let pk = if c.pk { " PRIMARY KEY" } else { "" };
                ddl.push_str(&format!("  {} {}{}{}{}\n", c.nombre, c.tipo, nn, pk, coma));
            }
            ddl.push_str(");");
            Ok((cols, ddl))
        }
        SesionDb::Mysql(conn) => {
            let rows: Vec<(String, String, String, String, Option<String>)> = conn
                .exec(
                    "SELECT COLUMN_NAME, COLUMN_TYPE, IS_NULLABLE, COLUMN_KEY, COLUMN_DEFAULT \
                     FROM information_schema.COLUMNS \
                     WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? \
                     ORDER BY ORDINAL_POSITION",
                    (&obj.nombre,),
                )
                .map_err(|e| format!("MySQL: {e}"))?;
            let cols = rows
                .into_iter()
                .map(|(nombre, tipo, nul, key, def)| ColumnaEsquema {
                    nombre,
                    tipo,
                    nullable: nul == "YES",
                    pk: key == "PRI",
                    defecto: def.unwrap_or_default(),
                })
                .collect();
            let ddl: String = conn
                .query_first::<(String, String), _>(format!(
                    "SHOW CREATE TABLE `{}`",
                    obj.nombre.replace('`', "``")
                ))
                .ok()
                .flatten()
                .map(|(_, s)| s)
                .unwrap_or_default();
            Ok((cols, ddl))
        }
    }
}

pub fn ejecutar_sql(
    sesion: &mut SesionDb,
    sql: &str,
    solo_lectura: bool,
    limite: usize,
) -> ResultadoSql {
    let inicio = Instant::now();
    let sql_trim = sql.trim();
    if sql_trim.is_empty() {
        return ResultadoSql {
            columnas: Vec::new(),
            filas: Vec::new(),
            duracion_ms: 0,
            mensaje: Some("Escribe una consulta SQL para ejecutar.".into()),
            error: None,
        };
    }

    if solo_lectura && es_consulta_escritura(sql_trim) {
        return ResultadoSql {
            columnas: Vec::new(),
            filas: Vec::new(),
            duracion_ms: 0,
            mensaje: None,
            error: Some(
                "Modo SOLO LECTURA activo: consulta de escritura bloqueada. Pulsa Ctrl+R para alternar."
                    .into(),
            ),
        };
    }

    let res = match sesion {
        SesionDb::Sqlite(conn) => ejecutar_sqlite(conn, sql_trim, limite),
        SesionDb::Postgres(client) => ejecutar_postgres(client, sql_trim, limite),
        SesionDb::Mysql(conn) => ejecutar_mysql(conn, sql_trim, limite),
    };
    let duracion_ms = inicio.elapsed().as_millis() as u64;
    match res {
        Ok((columnas, filas, msg)) => ResultadoSql {
            columnas,
            filas,
            duracion_ms,
            mensaje: msg,
            error: None,
        },
        Err(e) => ResultadoSql {
            columnas: Vec::new(),
            filas: Vec::new(),
            duracion_ms,
            mensaje: None,
            error: Some(e),
        },
    }
}

fn ejecutar_sqlite(
    conn: &mut rusqlite::Connection,
    sql: &str,
    limite: usize,
) -> Result<(Vec<String>, Vec<Vec<String>>, Option<String>), String> {
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let col_cnt = stmt.column_count();
    if col_cnt == 0 {
        let afect = stmt.execute([]).map_err(|e| e.to_string())?;
        return Ok((
            Vec::new(),
            Vec::new(),
            Some(format!("Consulta ejecutada · {afect} filas afectadas")),
        ));
    }
    let columnas: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut filas = Vec::new();
    while let Some(r) = rows.next().map_err(|e| e.to_string())? {
        if filas.len() >= limite {
            break;
        }
        let mut fila = Vec::with_capacity(col_cnt);
        for i in 0..col_cnt {
            let val = match r.get_ref_unwrap(i) {
                ValueRef::Null => "NULL".into(),
                ValueRef::Integer(n) => n.to_string(),
                ValueRef::Real(f) => {
                    if f.fract() == 0.0 {
                        format!("{f:.1}")
                    } else {
                        format!("{f:.2}")
                    }
                }
                ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
                ValueRef::Blob(b) => format!("<BLOB {} B>", b.len()),
            };
            fila.push(val);
        }
        filas.push(fila);
    }
    Ok((columnas, filas, None))
}

fn ejecutar_postgres(
    client: &mut postgres::Client,
    sql: &str,
    limite: usize,
) -> Result<(Vec<String>, Vec<Vec<String>>, Option<String>), String> {
    if es_consulta_escritura(sql) {
        let afect = client.execute(sql, &[]).map_err(|e| e.to_string())?;
        return Ok((
            Vec::new(),
            Vec::new(),
            Some(format!("Consulta ejecutada · {afect} filas afectadas")),
        ));
    }
    let rows = client.query(sql, &[]).map_err(|e| e.to_string())?;
    if rows.is_empty() {
        return Ok((Vec::new(), Vec::new(), Some("0 filas devueltas".into())));
    }
    let columnas: Vec<String> = rows[0]
        .columns()
        .iter()
        .map(|c| c.name().to_string())
        .collect();
    let mut filas = Vec::new();
    for r in rows.iter().take(limite) {
        let mut fila = Vec::with_capacity(columnas.len());
        for (i, col) in r.columns().iter().enumerate() {
            fila.push(pg_valor_a_texto(r, i, col.type_()));
        }
        filas.push(fila);
    }
    Ok((columnas, filas, None))
}

fn pg_valor_a_texto(r: &postgres::Row, i: usize, ty: &Type) -> String {
    match *ty {
        Type::BOOL => r
            .try_get::<_, Option<bool>>(i)
            .ok()
            .flatten()
            .map(|b| b.to_string())
            .unwrap_or_else(|| "NULL".into()),
        Type::INT2 => r
            .try_get::<_, Option<i16>>(i)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "NULL".into()),
        Type::INT4 => r
            .try_get::<_, Option<i32>>(i)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "NULL".into()),
        Type::INT8 => r
            .try_get::<_, Option<i64>>(i)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "NULL".into()),
        Type::FLOAT4 => r
            .try_get::<_, Option<f32>>(i)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "NULL".into()),
        Type::FLOAT8 => r
            .try_get::<_, Option<f64>>(i)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "NULL".into()),
        Type::BYTEA => r
            .try_get::<_, Option<Vec<u8>>>(i)
            .ok()
            .flatten()
            .map(|b| format!("<BYTEA {} B>", b.len()))
            .unwrap_or_else(|| "NULL".into()),
        _ => r
            .try_get::<_, Option<String>>(i)
            .ok()
            .flatten()
            .unwrap_or_else(|| "NULL".into()),
    }
}

fn ejecutar_mysql(
    conn: &mut mysql::PooledConn,
    sql: &str,
    limite: usize,
) -> Result<(Vec<String>, Vec<Vec<String>>, Option<String>), String> {
    let res = conn.query_iter(sql).map_err(|e| e.to_string())?;
    let cols_meta = res.columns();
    if cols_meta.as_ref().is_empty() {
        let afect = res.affected_rows();
        return Ok((
            Vec::new(),
            Vec::new(),
            Some(format!("Consulta ejecutada · {afect} filas afectadas")),
        ));
    }
    let columnas: Vec<String> = cols_meta
        .as_ref()
        .iter()
        .map(|c| c.name_str().to_string())
        .collect();
    let mut filas = Vec::new();
    for row_res in res {
        if filas.len() >= limite {
            break;
        }
        let row = row_res.map_err(|e| e.to_string())?;
        let mut fila = Vec::with_capacity(columnas.len());
        for i in 0..columnas.len() {
            let txt = match row.as_ref(i) {
                Some(mysql::Value::NULL) | None => "NULL".into(),
                Some(mysql::Value::Bytes(b)) => String::from_utf8_lossy(b).to_string(),
                Some(mysql::Value::Int(n)) => n.to_string(),
                Some(mysql::Value::UInt(n)) => n.to_string(),
                Some(mysql::Value::Float(f)) => f.to_string(),
                Some(mysql::Value::Double(f)) => f.to_string(),
                Some(mysql::Value::Date(y, m, d, h, mi, s, _)) => {
                    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}")
                }
                Some(v) => format!("{v:?}"),
            };
            fila.push(txt);
        }
        filas.push(fila);
    }
    Ok((columnas, filas, None))
}

pub fn query_select_tabla(motor: MotorDb, obj: &ObjetoDb, pagina: usize, tam_pagina: usize) -> String {
    let offset = pagina * tam_pagina;
    match motor {
        MotorDb::Sqlite => format!(
            "SELECT * FROM \"{}\"\nLIMIT {tam_pagina} OFFSET {offset};",
            obj.nombre.replace('"', "\"\"")
        ),
        MotorDb::Postgres => format!(
            "SELECT * FROM \"{}\".\"{}\"\nLIMIT {tam_pagina} OFFSET {offset};",
            obj.esquema.replace('"', "\"\""),
            obj.nombre.replace('"', "\"\"")
        ),
        MotorDb::Mysql => format!(
            "SELECT * FROM `{}`\nLIMIT {tam_pagina} OFFSET {offset};",
            obj.nombre.replace('`', "``")
        ),
    }
}

fn expandir_tilde(s: &str) -> String {
    if let Some(rest) = s.strip_prefix("~/") {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        format!("{home}/{rest}")
    } else {
        s.to_string()
    }
}
