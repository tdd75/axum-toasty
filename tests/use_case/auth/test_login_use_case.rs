#[cfg(test)]
mod login_use_case_tests {
    use crate::setup::app::TestApp;
    use axum::http::HeaderMap;
    use axum_toasty::{
        core::context::Context,
        dto::{auth_dto::LoginDTO, user_dto::UserCreateDTO},
        use_case::auth::login_use_case,
    };

    #[tokio::test]
    async fn test_login_success() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let dto = UserCreateDTO {
            role: None,
            email: "test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+11234567890".to_string()),
        };
        let user = crate::setup::fixture::create_verified_user(&context, dto)
            .await
            .unwrap()
            .data;

        let dto = LoginDTO {
            email: user.email.clone(),
            password: "password123@".to_string(), // Default test password
            remember: true,
        };
        let headers = HeaderMap::new();

        let result = login_use_case::execute(&context, dto, headers).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.status.as_u16(), 200);
        assert!(!response.data.access.is_empty());
        assert!(!response.data.refresh.is_empty());
        assert!(response.headers.is_some());
    }

    #[tokio::test]
    async fn test_login_user_not_found() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        let dto = LoginDTO {
            email: "nonexistent@example.com".to_string(),
            password: "password123@".to_string(),
            remember: true,
        };
        let headers = HeaderMap::new();

        let result = login_use_case::execute(&context, dto, headers).await;
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 404);
        assert_eq!(error.message, "Email has not been registered");
    }

    #[tokio::test]
    async fn test_login_wrong_password() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let dto = UserCreateDTO {
            role: None,
            email: "test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+11234567890".to_string()),
        };
        let user = crate::setup::fixture::create_verified_user(&context, dto)
            .await
            .unwrap()
            .data;

        let dto = LoginDTO {
            email: user.email.clone(),
            password: "wrong_password".to_string(),
            remember: true,
        };
        let headers = HeaderMap::new();

        let result = login_use_case::execute(&context, dto, headers).await;
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 401);
        assert_eq!(error.message, "Password is incorrect");
    }

    #[tokio::test]
    async fn test_login_empty_password() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let dto = UserCreateDTO {
            role: None,
            email: "test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+11234567890".to_string()),
        };
        let user = crate::setup::fixture::create_verified_user(&context, dto)
            .await
            .unwrap()
            .data;

        let dto = LoginDTO {
            email: user.email.clone(),
            password: "".to_string(),
            remember: true,
        };
        let headers = HeaderMap::new();

        let result = login_use_case::execute(&context, dto, headers).await;
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 401);
        assert_eq!(error.message, "Password is incorrect");
    }

    #[tokio::test]
    async fn test_login_ignores_email_case() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let dto = UserCreateDTO {
            role: None,
            email: "test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+11234567890".to_string()),
        };
        let _user = crate::setup::fixture::create_verified_user(&context, dto)
            .await
            .unwrap()
            .data;

        let dto = LoginDTO {
            email: "TEST@EXAMPLE.COM".to_string(),
            password: "password123@".to_string(),
            remember: true,
        };

        let headers = HeaderMap::new();

        let result = login_use_case::execute(&context, dto, headers).await;
        assert!(result.is_ok());
    }
}
