use axum_toasty::dto::user_dto::UserCreateDTO;
use axum_toasty::use_case::user::{delete_user_use_case, get_user_use_case};

use crate::setup::app::TestApp;

mod delete_user_tests {
    use axum_toasty::{core::context::Context, use_case::user::create_user_use_case};

    use super::*;

    #[tokio::test]
    async fn should_delete_user_successfully() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // First, create a user
        let dto = UserCreateDTO {
            role: None,
            email: "delete_test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Bob".to_string()),
            last_name: Some("Johnson".to_string()),
            phone: Some("+15551234567".to_string()),
        };

        let created_user = create_user_use_case::execute(&context, dto).await?;

        // Delete the user
        let delete_result = delete_user_use_case::execute(&context, created_user.data.id).await;

        match delete_result {
            Ok(_) => {
                // Verify the user no longer exists
                let read_result = get_user_use_case::execute(&context, created_user.data.id).await;
                match read_result {
                    Ok(_) => Err(eyre::eyre!(
                        "User should not exist after deletion".to_string(),
                    )),
                    Err(_) => Ok::<_, eyre::Report>(()), // Expected: user not found
                }
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }
}
