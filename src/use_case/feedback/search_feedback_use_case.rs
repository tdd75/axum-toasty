use std::collections::{HashMap, HashSet};

use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::{FEEDBACK_DEFAULT_PAGE_SIZE, ROLE_ADMIN},
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::feedback_dto::{FeedbackDTO, FeedbackListDTO, SearchFeedbackDTO},
    repository::{
        feedback_repository::{self, FeedbackSearchParams},
        user_repository::{self, UserSearchParams},
    },
};

pub async fn execute(
    context: &Context,
    dto: SearchFeedbackDTO,
) -> Result<ResponseDTO<FeedbackListDTO>, ErrorDTO> {
    let current_user = context.user.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })?;

    let is_admin = current_user.role == ROLE_ADMIN;
    let user_filter = if is_admin && dto.mine != Some(true) {
        None
    } else {
        Some(current_user.id)
    };

    let (items, total_count) = feedback_repository::search(
        context,
        &FeedbackSearchParams {
            user_id: user_filter,
            kind: dto.kind.as_ref().map(|k| k.as_ref()),
            status: dto.status.as_ref().map(|s| s.as_ref()),
            page: dto.page,
            page_size: Some(dto.page_size.unwrap_or(FEEDBACK_DEFAULT_PAGE_SIZE)),
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;

    let author_ids: Vec<Uuid> = items
        .iter()
        .map(|item| item.user_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let authors: HashMap<Uuid, _> = if author_ids.is_empty() {
        HashMap::new()
    } else {
        let (users, _) = user_repository::search(
            context,
            &UserSearchParams {
                ids: Some(&author_ids),
                ..Default::default()
            },
        )
        .await
        .map_err(ErrorDTO::map_internal_error)?;
        users.into_iter().map(|u| (u.id, u)).collect()
    };

    let dtos = items
        .into_iter()
        .map(|item| {
            let author = authors.get(&item.user_id);
            FeedbackDTO::from_model(item, author)
        })
        .collect();

    Ok(ResponseDTO::new(
        StatusCode::OK,
        FeedbackListDTO {
            items: dtos,
            count: total_count,
        },
    ))
}
