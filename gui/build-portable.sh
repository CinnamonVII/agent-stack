#!/usr/bin/env bash
# Build portable: un seul binaire autonome, copiable n'importe où
# (racine du repo agent-stack, gui/, clé USB...). Aucun état, aucune config:
# le repo est auto-détecté au lancement.
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release

os="$(uname -s | tr '[:upper:]' '[:lower:]')"
arch="$(uname -m)"
ext=""
case "$os" in
  mingw*|msys*|cygwin*) os="windows"; ext=".exe" ;;
  darwin) os="macos" ;;
esac

src="target/release/agent-stack-gui${ext}"
mkdir -p dist
dest="dist/agent-stack-gui-${os}-${arch}${ext}"
cp "$src" "$dest"

if command -v strip >/dev/null 2>&1; then
  strip "$dest" || true
fi

size="$(du -h "$dest" | cut -f1)"
echo "binaire portable: $dest ($size)"
echo "copie-le où tu veux, lance-le: il trouve le repo tout seul"
echo "(ancêtres de l'exécutable, puis dossier courant, sinon ~/agent-stack)."
