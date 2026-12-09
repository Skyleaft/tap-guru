#!/bin/sh
set -eu

FE_HOST="${FE_HOST:-127.0.0.1}"
FE_PORT="${FE_PORT:-3000}"
export HOST="$FE_HOST"
export PORT_FE="$FE_PORT"

# Start SvelteKit SSR via Bun on loopback
PORT="$FE_PORT" HOST="$FE_HOST" ORIGIN="${PUBLIC_BASE_URL:-http://127.0.0.1:8080}" bun run /app/fe/index.js &
FE_PID=$!

# Start Rust Axum Backend Gateway on :8080
/app/tapguru-backend &
BE_PID=$!

shutdown() {
    echo "Shutting down TapGuru processes..."
    kill -TERM "$BE_PID" 2>/dev/null || true
    kill -TERM "$FE_PID" 2>/dev/null || true
    wait "$BE_PID" 2>/dev/null || true
    wait "$FE_PID" 2>/dev/null || true
}

trap shutdown INT TERM

# Wait until either process exits, then gracefully tear down the other
while kill -0 "$BE_PID" 2>/dev/null && kill -0 "$FE_PID" 2>/dev/null; do
    sleep 1
done

shutdown
exit 1
