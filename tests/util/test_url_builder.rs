use axum_toasty::util::url_builder::{UrlBuilder, url_decode, url_encode};

#[test]
fn builds_complete_url() {
    let url = UrlBuilder::new("example.com")
        .scheme("https")
        .username("user")
        .password("pass")
        .port(8443)
        .path("/api/v1/users")
        .query("limit=10")
        .fragment("top")
        .build();

    assert_eq!(
        url,
        "https://user:pass@example.com:8443/api/v1/users?limit=10#top"
    );
}

#[test]
fn normalizes_path_prefix() {
    assert_eq!(
        UrlBuilder::new("example.com").path("api/v1/users").build(),
        "example.com/api/v1/users"
    );
}

#[test]
fn encodes_and_decodes_values() {
    assert_eq!(url_encode("hello world"), "hello%20world");
    assert_eq!(url_decode("hello%20world").unwrap(), "hello world");
    assert_eq!(url_decode("hello+world").unwrap(), "hello world");
}

#[test]
fn rejects_invalid_encoding() {
    assert!(url_decode("hello%").is_err());
    assert!(url_decode("hello%ZZ").is_err());
}
