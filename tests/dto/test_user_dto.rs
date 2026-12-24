use axum_toasty::dto::user_dto::{
    UserCreateDTO, UserDTO, UserListDTO, UserSearchParamsDTO, UserSimpleDTO, UserUpdateDTO,
    UserWithRelations,
};
use axum_toasty::model::user::User;
use chrono::Utc;
use uuid::Uuid;

fn sample_user(id: Uuid, email: &str) -> User {
    let now = Utc::now().to_rfc3339();
    User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        id,
        email: email.to_string(),
        password: "password".to_string(),
        role: "user".to_string(),
        first_name: Some("John".to_string()),
        last_name: Some("Doe".to_string()),
        display_name: None,
        phone: Some("+1123456789".to_string()),
        created_at: Some(now.clone()),
        updated_at: Some(now),
        created_user_id: None,
        updated_user_id: None,
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    }
}

#[test]
fn converts_model_to_user_simple_dto() {
    let dto = UserSimpleDTO::from(sample_user(Uuid::from_u128(1), "simple@example.com"));
    assert_eq!(dto.id, Uuid::from_u128(1));
    assert_eq!(dto.email, "simple@example.com");
}

#[test]
fn converts_user_with_relations_to_user_dto() {
    let dto: UserDTO = UserWithRelations {
        model: sample_user(Uuid::from_u128(1), "user@example.com"),
        created_user: Some(sample_user(Uuid::from_u128(2), "creator@example.com")),
        updated_user: Some(sample_user(Uuid::from_u128(3), "updater@example.com")),
    }
    .into();

    assert_eq!(dto.id, Uuid::from_u128(1));
    assert_eq!(dto.email, "user@example.com");
    assert_eq!(
        dto.created_user.as_ref().unwrap().email,
        "creator@example.com"
    );
    assert_eq!(
        dto.updated_user.as_ref().unwrap().email,
        "updater@example.com"
    );
}

#[test]
fn creates_input_dtos() {
    let create_dto = UserCreateDTO {
        role: None,
        email: "create@example.com".to_string(),
        password: "password".to_string(),
        first_name: Some("Create".to_string()),
        last_name: None,
        phone: None,
    };
    let update_dto = UserUpdateDTO {
        email: Some("update@example.com".to_string()),
        first_name: None,
        last_name: Some("Updated".to_string()),
        phone: None,
    };
    let search_dto = UserSearchParamsDTO {
        role: None,
        email: Some("search@example.com".to_string()),
        first_name: None,
        last_name: None,
        page: Some(2),
        page_size: Some(20),
        order_by: Some("+created_at".to_string()),
    };

    assert_eq!(create_dto.email, "create@example.com");
    assert_eq!(update_dto.last_name.as_deref(), Some("Updated"));
    assert_eq!(search_dto.page, Some(2));
}

#[test]
fn creates_user_list_dto() {
    let list = UserListDTO {
        items: vec![
            UserWithRelations {
                model: sample_user(Uuid::from_u128(1), "first@example.com"),
                created_user: None,
                updated_user: None,
            }
            .into(),
            UserWithRelations {
                model: sample_user(Uuid::from_u128(2), "second@example.com"),
                created_user: None,
                updated_user: None,
            }
            .into(),
        ],
        count: 2,
    };

    assert_eq!(list.count, 2);
    assert_eq!(list.items.len(), 2);
    assert_eq!(list.items[0].email, "first@example.com");
}
