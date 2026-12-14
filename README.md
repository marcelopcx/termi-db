# Termi-DB

Cliente de bases de datos SQL para la terminal estilo DBeaver con soporte nativo para SQLite, PostgreSQL y MySQL/MariaDB, editor SQL resaltado, grid de datos ordenable, inspector de esquema/DDL y modo seguro de solo lectura.

Todo está integrado en un único binario de Rust (~4.8 MB) escrito con `ratatui` que no depende de `psql`, `mysql` ni `sqlite3` instalados en el sistema. Funciona en macOS y Linux con teclado y ratón, soporta conexiones TLS (Supabase, Neon, RDS, servidores locales), exporta resultados a CSV o JSON y protege tus bases de producción arrancando en modo `SOLO LECTURA`.

| Explorador, editor SQL y grid de datos | Estructura de tabla |
|---|---|
| ![Explorador de tablas, editor SQL resaltado y grid interactivo](docs/img/principal.png) | ![Inspector de columnas, claves primarias y tipos en Catppuccin](docs/img/estructura.png) |
| **DDL e índices** | **Atajos** |
| ![Definición DDL e índices en tema Tokyo Night](docs/img/ddl.png) | ![Hoja de atajos en tema Tokyo Night](docs/img/atajos.png) |

## Instalación

### 1. Requisitos

- **Obligatorio**: Rust (`cargo`). Los drivers de SQLite, PostgreSQL y MySQL se compilan dentro del binario.

### 2. Compilar e instalar

```bash
git clone https://github.com/marcelopcx/termi-db.git
cd termi-db
sh install.sh
```

Esto instala el binario en `~/.local/bin/termi-db`.

### 3. Abrir (y alias opcional)

```bash
termi-db                                  # Abre tus conexiones guardadas
termi-db ./mi_base.sqlite                 # Abre un archivo SQLite directo
termi-db postgres://user:pass@host/db     # Conecta directo a PostgreSQL
termi-db mysql://user:pass@host/db        # Conecta directo a MySQL / MariaDB
termi-db --scripts ~/mi_carpeta_sql       # Carpeta personalizada de scripts .sql
termi-db --read-only                      # Modo seguro solo lectura
termi-db --demo                           # Base SQLite interactiva de ejemplo
```

Alias recomendado en `~/.zshrc` o `~/.bashrc`:

```bash
alias db='termi-db --read-only'
```

## Qué incluye

- **3 motores integrados**: **SQLite** embebido (`rusqlite`), **PostgreSQL** (con TLS automático para nube/remoto) y **MySQL / MariaDB** (con TLS), gestionados desde un selector de conexiones (`F3`).
- **Explorador de esquema y scripts `.sql` (`S`)**: alterna el panel izquierdo entre **Tablas/vistas** (con conteo de filas y filtro `/`) y tus **Scripts `.sql`** guardados en `~/sql` (o `--scripts`), con creación (`n`), renombrado (`r`), borrado (`d`) y guardado directo con `Ctrl+S`.
- **Editor SQL integrado (`i`) + `$EDITOR` (`e`)**: resaltado de palabras clave SQL, cadenas y números; ejecución inmediata con `F5` o `Ctrl+Enter`, e historial persistente en `~/.config/termi-db/history.json`.
- **Grid interactivo y vistas (`1`–`4`)**: navegación celda por celda, ordenamiento por columna (`o`), paginación (`[` / `]`), inspector de celda completa (`Enter`), vista de **Estructura** (`2`), **DDL e índices** (`3`), **Historial** (`4`) y zoom a pantalla completa (`z`).
- **Modo `SOLO LECTURA` por defecto**: bloquea `INSERT`, `UPDATE`, `DELETE`, `DROP` y `ALTER` para evitar accidentes en producción; alternable al vuelo con `Ctrl+R`.
- **Portapapeles y exportación**: copia una celda (`y`), copia la fila completa como JSON (`Ctrl+Y` o clic derecho), exporta cualquier resultado a **CSV** o **JSON** (`x`) y alterna entre 5 temas truecolor (`F2`).

## Atajos

Todo funciona también con el ratón (clic en tablas, pestañas y botón ejecutar, scroll y clic derecho para copiar la fila como JSON). Pulsa **`?`** dentro de la app para ver los atajos.

### Consultas y navegación

| Tecla | Acción |
|---|---|
| `F5` / `Ctrl+Enter` | Ejecutar la consulta SQL actual |
| `i` / `e` | Editar SQL integrado / Abrir consulta en `$EDITOR` |
| `Tab` / `Shift+Tab` | Alternar foco entre Explorador, Editor SQL y Resultados |
| `1` / `2` / `3` / `4` | Pestañas: Datos, Estructura, DDL e Historial |
| `←` / `→` / `↑` / `↓` | Navegar celdas en el grid o tablas en el explorador |
| `z` / `Ctrl+L` | Zoom en resultados / Ocultar panel Explorador |
| `F3` / `R` / `/` | Gestor de conexiones / Recargar esquema / Filtrar tablas o scripts |
| `S` / `Ctrl+S` | Alternar panel Tablas ↔ Scripts `.sql` / Guardar consulta como `.sql` |
| `n` / `r` / `d` | En Scripts `.sql`: nuevo archivo, renombrar o eliminar script |

### Datos, exportación y seguridad

| Tecla | Acción |
|---|---|
| `Enter` (en celda) | Abrir inspector con el valor completo de la celda |
| `o` | Ordenar resultados por la columna actual (ASC / DESC) |
| `[` / `]` | Página anterior / Página siguiente de la tabla |
| `y` / `Ctrl+Y` | Copiar celda / Copiar fila completa como JSON |
| `x` | Exportar resultados a **CSV** o **JSON** |
| `Ctrl+R` | Alternar modo **SOLO LECTURA** / **ESCRITURA** |
| `F2` / `?` / `q` | Cambiar tema (5 temas) / Ayuda / Salir |

## Cómo funciona

![Arquitectura de Termi-DB](docs/diagramas/arquitectura.svg)

`termi-db` se conecta directamente al motor elegido usando drivers nativos en Rust (`rusqlite`, `postgres` + `native-tls`, `mysql`). Antes de ejecutar cualquier sentencia, el guardia de solo lectura analiza el SQL (ignorando comentarios iniciales) para impedir escrituras accidentales cuando `SOLO LECTURA` está activo.

- **Conexiones guardadas y preferencias**: `~/.config/termi-db/config.json`
- **Historial persistente de consultas**: `~/.config/termi-db/history.json`
- **Carpeta de scripts `.sql` por defecto**: `~/sql` (configurable con `--scripts`)

## Estructura del código

```text
src/
  main.rs    arranque, CLI (URL/SQLite, --read-only, --demo) y handoff a $EDITOR
  app.rs     estado, navegación de grid, ordenamiento, exportación CSV/JSON y modales
  ui.rs      explorador, editor SQL resaltado, grid de datos, estructura, DDL y 5 temas
  motor.rs   drivers SQLite/PostgreSQL/MySQL, guardia solo lectura y base demo en memoria
  estado.rs  conexiones persistentes, preferencias y portapapeles
  tipos.rs   modelos, paletas truecolor y utilidades
docs/        diagrama de arquitectura y capturas
install.sh   compila en release e instala en ~/.local/bin/termi-db
```

## Licencia

[GNU AGPL v3](LICENSE). Puedes usarlo, modificarlo y compartirlo libremente; si distribuyes una versión modificada o la ofreces como servicio en red, debes publicar también tus cambios bajo la misma licencia.
