#!/usr/bin/env bash
# Releases what is on main of both repos to prod: checks they are clean and pushed, backs up the
# database, copies the code to the server, makes sure its .env.prod has every variable, then
# rolls out the backend (with migrations) and the frontend without downtime.
# Usage: scripts/release-prod.sh <user@host> <frontend dir> <public url>
set -euo pipefail

host=$1
fe=$2
url=$3

ready() {
	local dir=$1
	if [ -n "$(git -C "$dir" status --porcelain)" ]; then
		echo "$dir has uncommitted changes" >&2
		exit 1
	fi
	git -C "$dir" fetch -q origin main
	if [ "$(git -C "$dir" rev-parse HEAD)" != "$(git -C "$dir" rev-parse origin/main)" ]; then
		echo "$dir is not the same as origin/main; push or pull first" >&2
		exit 1
	fi
	echo "$dir: $(git -C "$dir" log --oneline -1)"
}

ready .
ready "$fe"

echo "Backing up the database..."
ssh "$host" 'cd /opt/axum-toasty && make prod-db-backup'

echo "Copying code..."
rsync -az --delete --exclude .git --exclude node_modules --exclude build --exclude .svelte-kit \
	--exclude test-results --exclude playwright-report --exclude '.env*' --exclude src/lib/paraglide \
	"$fe/" "$host:/opt/my-sveltekit/"
rsync -az --delete --exclude .git --exclude target --exclude data --exclude logs \
	--include '.env.example' --include '.env.prod.example' --exclude '.env*' \
	--exclude node_modules --exclude coverage ./ "$host:/opt/axum-toasty/"

# Every variable in .env.prod.example must be set (even empty) in the server's .env.prod.
missing=$(ssh "$host" 'cd /opt/axum-toasty && comm -23 \
	<(grep -oE "^[A-Z_][A-Z0-9_]*=" .env.prod.example | sort -u) \
	<(grep -oE "^[A-Z_][A-Z0-9_]*=" .env.prod | sort -u)')
if [ -n "$missing" ]; then
	echo "Add these to /opt/axum-toasty/.env.prod on the server first:" >&2
	echo "$missing" >&2
	exit 1
fi

echo "Deploying the backend (log: /root/deploy-be.log)..."
ssh "$host" 'cd /opt/axum-toasty && make deploy > /root/deploy-be.log 2>&1 || { tail -20 /root/deploy-be.log; exit 1; }
	grep -E "Applied:" /root/deploy-be.log || true; tail -1 /root/deploy-be.log'
echo "Deploying the frontend (log: /root/deploy-fe.log)..."
ssh "$host" 'cd /opt/my-sveltekit && make deploy > /root/deploy-fe.log 2>&1 || { tail -20 /root/deploy-fe.log; exit 1; }
	tail -1 /root/deploy-fe.log'

status=$(curl -s -o /dev/null -w '%{http_code}' "$url/api/v1/health/")
echo "Health check: $status"
[ "$status" = 200 ]
