use axum_toasty::util::secret::{open, seal};

#[test]
fn test_seal_round_trips_and_rejects_other_purposes() {
    let sealed = seal("secret", "token", "refresh-token").unwrap();
    assert_ne!(sealed, "refresh-token");
    assert_eq!(open("secret", "token", &sealed).unwrap(), "refresh-token");
    assert!(open("secret", "state", &sealed).is_err());
    assert!(open("other", "token", &sealed).is_err());
}
