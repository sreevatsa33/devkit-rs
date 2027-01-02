
#!/usr/bin/env bash
set -euo pipefail

SOURCE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="${DEVKIT_INSTALL_DIR:-$HOME/.local/bin}"
BINARY="$SOURCE_DIR/devkit"
DESTINATION="$INSTALL_DIR/devkit"
TEMP_BINARY=""

if [[ "$INSTALL_DIR" != /* || "$INSTALL_DIR" == "/" ]] || [[ -d "$INSTALL_DIR" && "$INSTALL_DIR" -ef / ]]; then
    echo "Error: Invalid installation directory."
    exit 1
fi

if [[ ! -f "$BINARY" ]]; then
    echo "Error: DEVKIT binary not found at $BINARY"
    exit 1
fi

if [[ ! -x "$BINARY" ]]; then
    echo "Error: DEVKIT binary is not executable."
    exit 1
fi

if ! command -v install >/dev/null 2>&1; then
    echo "Error: The install command is required."
    exit 1
fi

mkdir -p "$INSTALL_DIR"

if [[ -d "$DESTINATION" || -L "$DESTINATION" || "$INSTALL_DIR" -ef / ]]; then
    echo "Error: Unsafe installation destination." >&2
    exit 1
fi

TEMP_BINARY="$(mktemp "$INSTALL_DIR/.devkit.XXXXXX")"
trap 'if [[ -n "$TEMP_BINARY" && -f "$TEMP_BINARY" ]]; then rm -f "$TEMP_BINARY"; fi' EXIT

install -m 755 "$BINARY" "$TEMP_BINARY"
mv -f "$TEMP_BINARY" "$DESTINATION"
TEMP_BINARY=""

echo "DEVKIT installed successfully."
echo "Location: $DESTINATION"

case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        echo "Add this to your shell configuration:"
        echo "export PATH=\"$INSTALL_DIR:\$PATH\""
        ;;
esac
