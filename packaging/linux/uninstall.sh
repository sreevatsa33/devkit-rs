
#!/usr/bin/env bash
set -euo pipefail

INSTALL_DIR="${DEVKIT_INSTALL_DIR:-$HOME/.local/bin}"
BINARY="$INSTALL_DIR/devkit"

if [[ "$INSTALL_DIR" != /* || "$INSTALL_DIR" == "/" ]] || [[ -d "$INSTALL_DIR" && "$INSTALL_DIR" -ef / ]]; then
    echo "Error: Invalid installation directory."
    exit 1
fi

if [[ -f "$BINARY" || -L "$BINARY" ]]; then
    rm -f "$BINARY"
    echo "DEVKIT removed from $INSTALL_DIR."
else
    echo "DEVKIT installation not found."
fi
