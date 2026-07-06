#!/bin/sh
set -eu

live="/etc/letsencrypt/live/${PUBLIC_HOST}"

# temporary cert until certbot issues the real one
if [ ! -f "$live/fullchain.pem" ]; then
    mkdir -p "$live"
    openssl req -x509 -nodes -newkey rsa:2048 -days 1 -subj "/CN=${PUBLIC_HOST}" \
        -keyout "$live/privkey.pem" -out "$live/fullchain.pem" 2>/dev/null
    echo "$0: created temporary self-signed certificate for ${PUBLIC_HOST}"
fi

# reload when certbot renews
(
    last=$(stat -L -c %Y "$live/fullchain.pem" 2>/dev/null || echo 0)
    while sleep 60; do
        current=$(stat -L -c %Y "$live/fullchain.pem" 2>/dev/null || echo 0)
        if [ "$current" != "$last" ] && nginx -s reload; then
            last=$current
        fi
    done
) &
