#!/bin/sh
# Prepares a fresh dev container: .env, APP_KEY, node_modules, migrations. Then runs the given command.
set -eu
cd /app

[ -f .env ] || cp .env.example .env

if ! grep -q '^APP_KEY=.\+' .env; then
  echo "[dev] generating APP_KEY"
  cargo run --quiet -- key:generate
fi

if [ ! -x node_modules/.bin/vp ]; then
  echo "[dev] installing node_modules"
  npm ci
fi

echo "[dev] running migrations"
cargo run --quiet -- migrate --force

exec "$@"
