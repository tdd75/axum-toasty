use crate::config::setting::Setting;

pub fn google_redirect_uri(setting: &Setting) -> String {
    format!(
        "{}/api/v1/auth/google/callback/",
        setting.app_url.trim_end_matches('/')
    )
}

/// Short-lived, Lax so it survives the redirect back from Google.
pub fn google_cookie(name: &str, value: &str, max_age: i64) -> String {
    format!(
        "{name}={value}; Max-Age={max_age}; HttpOnly; SameSite=Lax; Secure; Path=/api/v1/auth/google/"
    )
}

/// Same-site paths only, in characters safe inside a cookie and an inline script.
pub fn safe_redirect_path(path: &str) -> Option<&str> {
    let safe = path.starts_with('/')
        && !path.starts_with("//")
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/-_.~?=&%+".contains(&b));
    safe.then_some(path)
}
