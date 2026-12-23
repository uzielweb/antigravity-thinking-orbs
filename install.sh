#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PLUGIN_DEST="$HOME/.gemini/config/plugins/thinking-orbs"
BUILD_DESKTOP=0

for arg in "$@"; do
  case "$arg" in
    --build-desktop|--with-desktop)
      BUILD_DESKTOP=1
      ;;
    -h|--help)
      echo "Uso: ./install.sh [--build-desktop]"
      echo ""
      echo "Instala o plugin Thinking Orbs no Google Antigravity (~/.gemini/config/plugins/thinking-orbs)."
      echo "  --build-desktop  (Windows) Também compila o widget desktop nativo em Rust (.exe)."
      exit 0
      ;;
  esac
done

echo "==> Instalando plugin Thinking Orbs em: $PLUGIN_DEST"
mkdir -p "$PLUGIN_DEST/assets" "$PLUGIN_DEST/hooks" "$PLUGIN_DEST/src"

# Preserva .state/ existente caso o usuário esteja atualizando
cp "$SCRIPT_DIR/plugin/plugin.json" \
   "$SCRIPT_DIR/plugin/mcp_config.json" \
   "$SCRIPT_DIR/plugin/hooks.json" \
   "$SCRIPT_DIR/plugin/package.json" \
   "$SCRIPT_DIR/plugin/build-ui.mjs" \
   "$SCRIPT_DIR/plugin/server.mjs" \
   "$SCRIPT_DIR/plugin/README.md" \
   "$PLUGIN_DEST/"
cp "$SCRIPT_DIR/plugin/assets/logo.svg" "$PLUGIN_DEST/assets/"
cp "$SCRIPT_DIR/plugin/hooks/report-state.mjs" "$PLUGIN_DEST/hooks/"
cp "$SCRIPT_DIR/plugin/src/app.ts" "$PLUGIN_DEST/src/"

echo "==> Instalando dependências e gerando interface (dist/app.html)..."
(cd "$PLUGIN_DEST" && npm install --legacy-peer-deps && npm run build)

if [ "$BUILD_DESKTOP" -eq 1 ]; then
  if command -v cargo >/dev/null 2>&1; then
    echo "==> Compilando widget desktop nativo em Rust (--release)..."
    (cd "$SCRIPT_DIR/desktop" && cargo build --release)
    if [ -f "$SCRIPT_DIR/desktop/target/release/thinking-orbs-desktop.exe" ]; then
      cp "$SCRIPT_DIR/desktop/target/release/thinking-orbs-desktop.exe" "$SCRIPT_DIR/thinking-orbs-desktop.exe"
      echo "==> Executável gerado em: $SCRIPT_DIR/thinking-orbs-desktop.exe"
    fi
  else
    echo "AVISO: 'cargo' não encontrado. Baixe o .exe pronto em:"
    echo "  https://github.com/uzielweb/antigravity-thinking-orbs/releases/latest"
  fi
else
  echo ""
  echo "Dica (Windows): para o widget flutuante no desktop (.exe), baixe a versão pronta em:"
  echo "  https://github.com/uzielweb/antigravity-thinking-orbs/releases/latest"
  echo "ou execute: ./install.sh --build-desktop"
fi

echo ""
echo "Instalação concluída!"
echo "No Antigravity:"
echo "  1. Abra o painel lateral (+) -> Thinking Orbs (ou use a barra lateral esquerda)."
echo "  2. Se não aparecer imediatamente, atualize a interface ou reinicie o Antigravity."
