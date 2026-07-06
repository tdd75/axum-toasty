use axum_toasty::core::translation::language::Language;

#[test]
fn picks_language_by_quality() {
    assert!(matches!(
        Language::from_accept_language("vi-VN,vi;q=0.9,en;q=0.8"),
        Language::Vietnamese
    ));
    assert!(matches!(
        Language::from_accept_language("en-US,en;q=0.9,vi;q=0.8"),
        Language::English
    ));
}

#[test]
fn defaults_to_english() {
    assert!(matches!(
        Language::from_accept_language("fr,de"),
        Language::English
    ));
    assert!(matches!(
        Language::from_accept_language(""),
        Language::English
    ));
}

#[test]
fn converts_to_locale() {
    assert_eq!(Language::English.to_locale(), "en");
    assert_eq!(Language::Vietnamese.to_locale(), "vi");
}
