use axum::http::HeaderMap;

pub fn get_device_info(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

/// City and country code Cloudflare adds to the request; the city only with its visitor
/// location headers turned on.
pub fn get_client_location(headers: &HeaderMap) -> (Option<String>, Option<String>) {
    let read = |name: &str| {
        headers
            .get(name)
            .map(|value| String::from_utf8_lossy(value.as_bytes()).trim().to_string())
            .filter(|value| !value.is_empty())
    };
    // XX is unknown and T1 is Tor.
    let country =
        read("cf-ipcountry").filter(|code| code.len() == 2 && code != "XX" && code != "T1");
    let city = country.as_ref().and(read("cf-ipcity"));
    (city, country)
}

pub fn get_client_ip(headers: &HeaderMap) -> Option<String> {
    if let Some(ip) = headers
        .get("cf-connecting-ip")
        .and_then(|v| v.to_str().ok())
    {
        return Some(ip.to_string());
    }
    // Try X-Forwarded-For header first (for proxied requests)
    if let Some(forwarded) = headers.get("x-forwarded-for")
        && let Ok(forwarded_str) = forwarded.to_str()
    {
        return Some(
            forwarded_str
                .split(',')
                .next()
                .unwrap_or("")
                .trim()
                .to_string(),
        );
    }

    // Try X-Real-IP header
    if let Some(real_ip) = headers.get("x-real-ip")
        && let Ok(ip_str) = real_ip.to_str()
    {
        return Some(ip_str.to_string());
    }

    None
}
