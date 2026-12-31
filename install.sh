#!/bin/sh
# Installs the geomeshy command on Linux and macOS:
#   curl -fsSL https://raw.githubusercontent.com/LucasLuchetta/GeoMeshy/main/install.sh | sh
# GEOMESHY_BIN changes the folder. Uses the ready file of the latest release, or cargo when there is none.
set -eu

main() {
  repo=https://github.com/LucasLuchetta/GeoMeshy
  url=${GEOMESHY_URL:-$repo/releases/latest/download}
  bin=${GEOMESHY_BIN:-$HOME/.local/bin}
  case $(uname -s) in
    Linux) os=linux ;;
    Darwin) os=macos ;;
    *) echo "No ready file for $(uname -s). On Windows use install.ps1." >&2; exit 1 ;;
  esac
  case $(uname -m) in
    x86_64 | amd64) cpu=x86_64 ;;
    arm64 | aarch64) cpu=aarch64 ;;
    *) cpu=$(uname -m) ;;
  esac
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  mkdir -p "$bin"
  if curl -fsSL "$url/geomeshy-$os-$cpu.tar.gz" -o "$tmp/geomeshy.tar.gz" &&
    tar -xzf "$tmp/geomeshy.tar.gz" -C "$tmp" && "$tmp/geomeshy" --help >/dev/null; then
    # A rename also works while an older geomeshy is running.
    cp "$tmp/geomeshy" "$bin/.geomeshy.new"
    mv -f "$bin/.geomeshy.new" "$bin/geomeshy"
  elif command -v cargo >/dev/null; then
    echo "No ready file for $os $cpu works here; compiling it, which takes a few minutes." >&2
    cargo install --locked --git "$repo" geomeshy-cli --bin geomeshy --root "$tmp/cargo"
    cp "$tmp/cargo/bin/geomeshy" "$bin/.geomeshy.new"
    mv -f "$bin/.geomeshy.new" "$bin/geomeshy"
  else
    echo "No ready file for $os $cpu works here. Install Rust from https://rustup.rs and run this again." >&2
    exit 1
  fi
  echo "Installed $bin/geomeshy"
  case ":$PATH:" in
    *":$bin:"*) ;;
    *) echo "Add it to your PATH: export PATH=\"$bin:\$PATH\"" ;;
  esac
}

main
