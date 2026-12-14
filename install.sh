#!/usr/bin/env sh
# Compila e instala termi-db en ~/.local/bin/termi-db (macOS y Linux)
set -eu

DEST="${TERMI_DB_BIN:-$HOME/.local/bin/termi-db}"

if ! command -v cargo >/dev/null 2>&1; then
  printf '  ! Falta cargo (instala Rust desde https://rustup.rs)\n' >&2
  exit 1
fi

printf 'Compilando termi-db (release)...\n'
cargo build --release

mkdir -p "$(dirname "$DEST")"
# Eliminar antes de copiar evita SIGKILL por caché de firma en Apple Silicon
rm -f "$DEST"
cp target/release/termi-db "$DEST"
chmod +x "$DEST"

printf '\n✔ Instalado en %s\n' "$DEST"

case ":$PATH:" in
  *":$(dirname "$DEST"):"*) ;;
  *)
    printf '\nAñade %s a tu PATH para ejecutar `termi-db` desde cualquier carpeta:\n' "$(dirname "$DEST")"
    printf '  export PATH="%s:$PATH"\n' "$(dirname "$DEST")"
    ;;
esac
