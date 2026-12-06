#!/bin/sh
set -eu

if [ "${CERTBOT_ENABLED:-true}" != true ]; then
    echo "certbot: disabled, nginx keeps its self-signed certificate"
    exec tail -f /dev/null
fi

host="${PUBLIC_HOST:?set PUBLIC_HOST}"
webroot=/var/www/certbot
email_args="--register-unsafely-without-email"
[ -n "${CERTBOT_EMAIL:-}" ] && email_args="--email ${CERTBOT_EMAIL}"

if echo "$host" | grep -Eq '^[0-9]+(\.[0-9]+){3}$'; then
    # IP certificates require the short-lived profile
    identifier="--ip-address $host --preferred-profile shortlived"
else
    identifier="-d $host -d www.$host"
fi

if [ ! -f "/etc/letsencrypt/renewal/$host.conf" ]; then
    until {
        # replace nginx's temporary self-signed cert
        rm -rf "/etc/letsencrypt/live/$host"
        # shellcheck disable=SC2086
        certbot certonly --webroot -w "$webroot" $identifier $email_args \
            --agree-tos --non-interactive --cert-name "$host"
    }; do
        echo "certbot: issuance failed, retrying in 60s"
        sleep 60
    done
fi

while :; do
    certbot renew --webroot -w "$webroot" --quiet || echo "certbot: renew failed"
    sleep 12h
done
