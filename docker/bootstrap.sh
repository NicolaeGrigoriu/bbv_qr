#!/usr/bin/env bash
# One-time: build the dev image and scaffold the Laravel Rust app inside it.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ -f Cargo.toml ]; then
  echo "Cargo.toml already exists - app is already scaffolded." >&2
  exit 1
fi

# Use the real user's IDs even under sudo, so files aren't owned by root.
export HOST_UID="${SUDO_UID:-$(id -u)}" HOST_GID="${SUDO_GID:-$(id -g)}"
if [ "$HOST_UID" = 0 ]; then
  echo "Run as your normal user (in the docker group), not as root." >&2
  exit 1
fi
docker compose build app

# Scaffold in a temp dir inside the container, then copy into the project
# without overwriting the Docker files that are already here.
docker compose run --rm --no-deps -it app bash -lc '
  set -e
  cd /tmp
  laravel new bbv_qr --rust
  cp -an /tmp/bbv_qr/. /workspace/
'

echo
echo "Scaffolded. Next: docker compose up   (app http://localhost:8000, pgAdmin http://localhost:5050)"
