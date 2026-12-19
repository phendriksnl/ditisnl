#!/usr/bin/env bash
# Rolt de ditisnl-web binary (x86_64-musl) + frontend uit naar de LXC op slachtedyk (nix/hosts.nix: ditisnl).
# Bouwen eerst:
#   nix shell nixpkgs#wasm-bindgen-cli_0_2_129 -c scripts/build-ditisnl.sh
#   cargo zigbuild --release -p ditisnl-web --target x86_64-unknown-linux-musl
set -euo pipefail
cd "$(dirname "$0")/.."
HOST="${1:-root@10.10.20.144}"
BIN=target/x86_64-unknown-linux-musl/release/ditisnl-web
[ -x "$BIN" ] || { echo "bouw eerst $BIN"; exit 1; }
[ -f dist/ditisnl/index.html ] || { echo "bouw eerst de frontend (scripts/build-ditisnl.sh)"; exit 1; }

echo "== binary -> $HOST"
scp -q "$BIN" "$HOST:/usr/local/bin/ditisnl-web.new"
echo "== frontend -> $HOST"
tar -C dist/ditisnl -cf - . | ssh "$HOST" 'rm -rf /usr/local/share/ditisnl.new && mkdir -p /usr/local/share/ditisnl.new && tar -C /usr/local/share/ditisnl.new -xf -'
echo "== omwisselen + herstarten"
ssh "$HOST" 'set -e
  mv -f /usr/local/bin/ditisnl-web.new /usr/local/bin/ditisnl-web && chmod +x /usr/local/bin/ditisnl-web
  rm -rf /usr/local/share/ditisnl && mv /usr/local/share/ditisnl.new /usr/local/share/ditisnl
  systemctl restart ditisnl-web && sleep 2 && systemctl is-active ditisnl-web'
echo "== klaar"
