use axum_toasty::core::layer::page_size_limit_layer::clamp_page_size_in_uri;
use http::Uri;

#[test]
fn clamps_page_size_query_param() {
    let uri: Uri = "/api/v1/user/?email=test&page=1&page_size=50"
        .parse()
        .unwrap();

    let clamped = clamp_page_size_in_uri(&uri, 20).unwrap();

    assert_eq!(
        clamped.to_string(),
        "/api/v1/user/?email=test&page=1&page_size=20"
    );
}

#[test]
fn leaves_uri_unchanged_when_page_size_is_under_limit() {
    let uri: Uri = "/api/v1/user/?page_size=10".parse().unwrap();

    assert!(clamp_page_size_in_uri(&uri, 20).is_none());
}

#[test]
fn adds_page_size_limit_when_query_is_missing() {
    let uri: Uri = "/api/v1/user/".parse().unwrap();

    let clamped = clamp_page_size_in_uri(&uri, 20).unwrap();

    assert_eq!(clamped.to_string(), "/api/v1/user/?page_size=20");
}

#[test]
fn adds_page_size_limit_when_page_size_query_param_is_missing() {
    let uri: Uri = "/api/v1/user/?email=test".parse().unwrap();

    let clamped = clamp_page_size_in_uri(&uri, 20).unwrap();

    assert_eq!(clamped.to_string(), "/api/v1/user/?email=test&page_size=20");
}

#[test]
fn ignores_invalid_page_size_values() {
    let uri: Uri = "/api/v1/user/?page_size=abc".parse().unwrap();

    assert!(clamp_page_size_in_uri(&uri, 20).is_none());
}

#[test]
fn clamps_page_size_when_another_query_param_is_not_valid_percent_encoding() {
    let uri: Uri = "/api/v1/user/?filter=%E0%A4%A&page_size=50"
        .parse()
        .unwrap();

    let clamped = clamp_page_size_in_uri(&uri, 20).unwrap();

    assert!(clamped.to_string().contains("page_size=20"));
}
