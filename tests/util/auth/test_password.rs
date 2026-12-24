use axum_toasty::util::auth::password::{
    PasswordConfig, generate_salt, hash_password_string, hash_password_with_config,
    validate_password_strength, verify_password,
};

#[tokio::test]
async fn hashes_and_verifies_password() {
    let hash = hash_password_string("StrongP@ss123").await.unwrap();
    assert!(!hash.is_empty());
    assert!(verify_password("StrongP@ss123", &hash).await.is_ok());
    assert!(verify_password("wrong", &hash).await.is_err());
}

#[tokio::test]
async fn supports_custom_config() {
    let config = PasswordConfig {
        memory_cost: 2048,
        time_cost: 2,
        parallelism: 1,
    };

    let hash = hash_password_with_config("StrongP@ss123", &config)
        .await
        .unwrap();
    assert!(verify_password("StrongP@ss123", &hash).await.is_ok());
}

#[test]
fn generates_unique_salts() {
    let salt1 = generate_salt();
    let salt2 = generate_salt();

    assert!(!salt1.is_empty());
    assert!(!salt2.is_empty());
    assert_ne!(salt1, salt2);
}

#[test]
fn validates_password_strength() {
    assert!(validate_password_strength("StrongP@ss123").is_ok());
    assert!(validate_password_strength("weak").is_err());
    assert!(validate_password_strength("lowercase123!").is_err());
    assert!(validate_password_strength("UPPERCASE123!").is_err());
}
