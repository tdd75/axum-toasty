use axum_toasty::util::cors::matches_origin_pattern;

#[test]
fn matches_exact_origin() {
    assert!(matches_origin_pattern(
        "https://example.com",
        "https://example.com"
    ));
    assert!(!matches_origin_pattern(
        "https://example.com",
        "https://other.com"
    ));
}

#[test]
fn matches_wildcard_patterns() {
    assert!(matches_origin_pattern("https://app.example.com", "*"));
    assert!(matches_origin_pattern(
        "https://api.example.com",
        "https://*.example.com"
    ));
    assert!(matches_origin_pattern(
        "http://app.example.com",
        "*://*.example.com"
    ));
}

#[test]
fn rejects_invalid_or_unsupported_patterns() {
    assert!(!matches_origin_pattern("", "https://example.com"));
    assert!(!matches_origin_pattern("https://example.com", ""));
    assert!(!matches_origin_pattern(
        "https://example.com",
        "example.com"
    ));
    assert!(!matches_origin_pattern(
        "https://example.com",
        "https://example.*"
    ));
}

#[test]
fn keeps_subdomain_rules_strict() {
    assert!(!matches_origin_pattern(
        "https://example.com",
        "https://*.example.com"
    ));
    assert!(!matches_origin_pattern(
        "https://fakemyapp.com",
        "https://*.myapp.com"
    ));
    assert!(matches_origin_pattern(
        "https://nested.api.example.com",
        "https://*.example.com"
    ));
}
