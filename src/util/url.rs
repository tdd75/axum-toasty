pub fn redact_url_credentials(url: &str) -> String {
    let Some(scheme_end) = url.find("://") else {
        return url.to_string();
    };
    let authority_start = scheme_end + 3;
    let authority_end = url[authority_start..]
        .find(['/', '?', '#'])
        .map(|index| authority_start + index)
        .unwrap_or(url.len());
    let authority = &url[authority_start..authority_end];
    let Some(at_index) = authority.rfind('@') else {
        return url.to_string();
    };
    let userinfo = &authority[..at_index];
    let Some(password_separator) = userinfo.find(':') else {
        return url.to_string();
    };

    let password_start = authority_start + password_separator + 1;
    let password_end = authority_start + at_index;

    format!("{}***{}", &url[..password_start], &url[password_end..])
}
