use axum_toasty::core::api::openapi::ApiDoc;
use utoipa::OpenApi;
use utoipa::openapi::RefOr;
use utoipa::openapi::security::{HttpAuthScheme, SecurityScheme};

#[test]
fn generates_openapi_document_with_paths() {
    let api_doc = ApiDoc::openapi();

    assert!(!api_doc.info.title.is_empty());
    assert!(!api_doc.info.version.is_empty());
    assert!(!api_doc.paths.paths.is_empty());
}

#[test]
fn includes_expected_security_schemes() {
    let api_doc = ApiDoc::openapi();
    let components = api_doc.components.expect("components should exist");

    let bearer = components
        .security_schemes
        .get("bearer_auth")
        .expect("bearer_auth should exist");
    match bearer {
        RefOr::T(SecurityScheme::Http(http)) => {
            assert!(matches!(http.scheme, HttpAuthScheme::Bearer));
            assert_eq!(http.bearer_format.as_deref(), Some("JWT"));
        }
        _ => panic!("expected bearer_auth to use HTTP bearer"),
    }

    assert_eq!(components.security_schemes.len(), 1);
}

#[test]
fn serializes_document_to_json() {
    let api_doc = ApiDoc::openapi();
    let json = serde_json::to_string(&api_doc).unwrap();

    assert!(json.contains("bearer_auth"));
    assert!(!json.contains("runbook_token"));
}
