use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use form_urlencoded::{Serializer, parse};
use http::{Uri, uri::PathAndQuery};

use crate::config::app::AppState;
use crate::core::db::pagination::clamp_page_size;

pub async fn page_size_limit_middleware(
    State(app_state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    if let Some(page_size_limit) = app_state.setting.page_size_limit
        && let Some(uri) = clamp_page_size_in_uri(req.uri(), page_size_limit)
    {
        *req.uri_mut() = uri;
    }

    next.run(req).await
}

pub fn clamp_page_size_in_uri(uri: &Uri, page_size_limit: u64) -> Option<Uri> {
    let mut changed = false;
    let mut has_page_size = false;
    let mut pairs = Vec::new();

    if let Some(query) = uri.query() {
        for (key, value) in parse(query.as_bytes()) {
            if key == "page_size" {
                has_page_size = true;

                if let Ok(page_size) = value.parse::<u64>()
                    && let Some(clamped_page_size) =
                        clamp_page_size(Some(page_size), Some(page_size_limit))
                    && clamped_page_size != page_size
                {
                    pairs.push((key.into_owned(), clamped_page_size.to_string()));
                    changed = true;
                    continue;
                }
            }

            pairs.push((key.into_owned(), value.into_owned()));
        }
    }

    if !has_page_size {
        pairs.push(("page_size".to_string(), page_size_limit.to_string()));
        changed = true;
    }

    if !changed {
        return None;
    }

    let path = uri.path();
    let query = Serializer::new(String::new()).extend_pairs(pairs).finish();
    let path_and_query = if query.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{query}")
    };

    let mut parts = uri.clone().into_parts();
    parts.path_and_query = Some(PathAndQuery::try_from(path_and_query).ok()?);
    Uri::from_parts(parts).ok()
}
