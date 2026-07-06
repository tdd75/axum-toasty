use axum::http::StatusCode;
use serde::{Deserialize, Serialize, Serializer, ser::Error as _};
use serde_json::json;

use axum_toasty::core::dto::error_dto::ErrorDTO;
use axum_toasty::core::dto::util::{ToJson, deserialize_with_fields, serialize_status_code};

#[derive(Debug, Deserialize, Serialize, PartialEq)]
struct TestDto {
    name: String,
    age: i32,
    email: Option<String>,
}

#[derive(Serialize)]
struct StatusHolder {
    #[serde(serialize_with = "serialize_status_code")]
    status: StatusCode,
}

#[derive(Serialize)]
struct JsonHolder {
    value: &'static str,
}

impl ToJson for JsonHolder {}

struct FailingJson;

impl Serialize for FailingJson {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Err(S::Error::custom("intentional serialization failure"))
    }
}

impl ToJson for FailingJson {}

#[test]
fn serializes_status_code_as_number() {
    let serialized = serde_json::to_string(&StatusHolder {
        status: StatusCode::NOT_FOUND,
    })
    .unwrap();

    assert!(serialized.contains("\"status\":404"));
}

#[test]
fn deserializes_body_and_collects_fields() {
    let result: Result<(TestDto, Vec<String>), ErrorDTO> = deserialize_with_fields(
        json!({
            "name": "John",
            "age": 30,
            "email": "john@example.com"
        }),
        "en",
    );

    let (dto, fields) = result.unwrap();
    assert_eq!(dto.name, "John");
    assert_eq!(dto.age, 30);
    assert_eq!(dto.email.as_deref(), Some("john@example.com"));
    assert!(fields.contains(&"name".to_string()));
    assert!(fields.contains(&"email".to_string()));
}

#[test]
fn rejects_non_object_body() {
    let result: Result<(TestDto, Vec<String>), ErrorDTO> =
        deserialize_with_fields(json!("not-an-object"), "en");

    let error = result.unwrap_err();
    assert_eq!(error.status, StatusCode::BAD_REQUEST);
    assert_eq!(error.message, "Request body must be a JSON object");
}

#[test]
fn rejects_object_that_does_not_match_dto_schema() {
    let result: Result<(TestDto, Vec<String>), ErrorDTO> =
        deserialize_with_fields(json!({"name": "John"}), "en");

    let error = result.unwrap_err();
    assert_eq!(error.status, StatusCode::BAD_REQUEST);
    assert!(error.message.starts_with("Invalid request body:"));
}

#[test]
fn serializes_to_json_helpers() {
    let json = JsonHolder { value: "ok" }.to_json();
    assert_eq!(json["value"], "ok");
    assert!(
        JsonHolder { value: "ok" }
            .to_json_string()
            .contains("\"ok\"")
    );
}

#[test]
fn returns_localized_error_json_when_serialization_fails() {
    assert_eq!(
        FailingJson.to_json(),
        json!({"error": "Failed to serialize error"})
    );
    assert_eq!(
        FailingJson.to_json_string(),
        r#"{"error":"Failed to serialize error"}"#
    );
}
