#!/bin/sh
# Default upstreams for a fresh start; scripts/rollout.sh rewrites them on each release.
set -eu

dir=/etc/nginx/upstreams
mkdir -p "$dir"
[ -f "$dir/backend.conf" ] || echo "server ${BACKEND_UPSTREAM} resolve;" >"$dir/backend.conf"
[ -f "$dir/frontend.conf" ] || echo "server ${FRONTEND_UPSTREAM} resolve;" >"$dir/frontend.conf"
