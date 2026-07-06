use axum_toasty::core::db::ordering::{SortOrder, parse_order_by};

#[derive(Clone, Debug, PartialEq)]
enum TestField {
    Id,
    CreatedAt,
}

fn parse_test_field(value: &str) -> Option<TestField> {
    match value {
        "id" => Some(TestField::Id),
        "created_at" => Some(TestField::CreatedAt),
        _ => None,
    }
}

#[test]
fn parses_mixed_ordering_and_ignores_invalid_fields() {
    let order_by = parse_order_by(Some(" +created_at, -id, unknown, ,id "), parse_test_field);

    assert_eq!(order_by.len(), 3);
    assert_eq!(order_by[0], (TestField::CreatedAt, SortOrder::Asc));
    assert_eq!(order_by[1], (TestField::Id, SortOrder::Desc));
    assert_eq!(order_by[2], (TestField::Id, SortOrder::Asc));
}

#[test]
fn returns_empty_ordering_without_an_expression() {
    assert!(parse_order_by(None, parse_test_field).is_empty());
}

#[test]
fn defaults_sort_direction_to_ascending() {
    assert!(matches!(SortOrder::default(), SortOrder::Asc));
}
