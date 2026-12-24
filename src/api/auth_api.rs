use axum::extract::Query;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Extension, Json};

use crate::core::context::Context;
use crate::core::layer::transaction_layer::CommitOnClientError;
use crate::{
    core::dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    dto::auth_dto::{
        ChangePasswordDTO, ForgotPasswordDTO, LoginDTO, RefreshTokenDTO, RegisterDTO,
        ResendVerificationDTO, ResetPasswordDTO, TokenPairDTO, VerifyEmailCodeDTO,
        VerifyEmailResultDTO, VerifyResetOtpDTO,
    },
    service::auth::{cookie_service, google_service},
    use_case::auth::{
        change_password_use_case, forgot_password_use_case, google_login_use_case, login_use_case,
        logout_use_case, refresh_token_use_case, register_use_case, resend_verification_use_case,
        reset_password_use_case, start_google_login_use_case, verify_email_code_use_case,
        verify_reset_otp_use_case,
    },
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/login/",
    tags = ["Auth"],
    request_body(
        content = LoginDTO,
        example = json!({ "email": "user@example.com", "password": "password123@" }),
    ),
    responses((status = 200, body = TokenPairDTO), (status = 403, body = ErrorDTO)),
)]
pub async fn login(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<LoginDTO>,
) -> Response {
    // An unverified login emails a new code, which must outlive the 403.
    keep_attempt_count(login_use_case::execute(&context, dto, headers).await)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register/",
    tags = ["Auth"],
    request_body(
        content = RegisterDTO,
        example = json!({ "email": "user@example.com", "password": "password123@", "first_name": "John", "last_name": "Doe" }),
    ),
    responses((status = 202, description = "Account created; a verification link was emailed")),
)]
pub async fn register(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<RegisterDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    register_use_case::execute(&context, dto, headers).await
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout/",
    tags = ["Auth"],
    security(("bearer_auth" = [])),
    responses((status = 204)),
)]
pub async fn logout(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    logout_use_case::execute(&context, headers).await
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh-token/",
    tags = ["Auth"],
    request_body(content = RefreshTokenDTO),
    responses((status = 200, body = TokenPairDTO)),
)]
pub async fn refresh_token(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<RefreshTokenDTO>,
) -> Result<ResponseDTO<TokenPairDTO>, ErrorDTO> {
    refresh_token_use_case::execute(&context, dto, headers).await
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/forgot-password/",
    tags = ["Auth"],
    request_body(
        content = ForgotPasswordDTO,
        example = json!({ "email": "user@example.com" }),
    ),
    responses((status = 204)),
)]
pub async fn forgot_password(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<ForgotPasswordDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    forgot_password_use_case::execute(&context, dto, &headers).await
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/verify-reset-otp/",
    tags = ["Auth"],
    request_body(
        content = VerifyResetOtpDTO,
        example = json!({ "email": "user@example.com", "otp": "123456" }),
    ),
    responses((status = 204), (status = 400, body = ErrorDTO)),
)]
pub async fn verify_reset_otp(
    Extension(context): Extension<Context>,
    Json(dto): Json<VerifyResetOtpDTO>,
) -> Response {
    keep_attempt_count(verify_reset_otp_use_case::execute(&context, dto).await)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/reset-password/",
    tags = ["Auth"],
    request_body(
        content = ResetPasswordDTO,
        example = json!({ "email": "user@example.com", "otp": "123456", "new_password": "newpassword123@" }),
    ),
    responses((status = 204)),
)]
pub async fn reset_password(
    Extension(context): Extension<Context>,
    Json(dto): Json<ResetPasswordDTO>,
) -> Response {
    keep_attempt_count(reset_password_use_case::execute(&context, dto).await)
}

/// Wrong codes are counted, so that write must survive the error response.
fn keep_attempt_count<T: serde::Serialize>(result: Result<ResponseDTO<T>, ErrorDTO>) -> Response {
    let mut response = result.into_response();
    response.extensions_mut().insert(CommitOnClientError);
    response
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/change-password/",
    tags = ["Auth"],
    security(("bearer_auth" = [])),
    request_body(content = ChangePasswordDTO),
    responses((status = 204)),
)]
pub async fn change_password(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<ChangePasswordDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    change_password_use_case::execute(&context, dto, headers).await
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/verify-email-code/",
    tags = ["Auth"],
    request_body(
        content = VerifyEmailCodeDTO,
        example = json!({ "email": "user@example.com", "code": "123456" }),
    ),
    responses((status = 200, body = VerifyEmailResultDTO), (status = 400, body = ErrorDTO)),
)]
pub async fn verify_email_code(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<VerifyEmailCodeDTO>,
) -> Response {
    keep_attempt_count(verify_email_code_use_case::execute(&context, dto, &headers).await)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/resend-verification/",
    tags = ["Auth"],
    request_body(
        content = ResendVerificationDTO,
        example = json!({ "email": "user@example.com" }),
    ),
    responses((status = 204)),
)]
pub async fn resend_verification(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<ResendVerificationDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    resend_verification_use_case::execute(&context, dto, headers).await
}

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
pub struct GoogleLoginQuery {
    /// Same-site path to open after signing in.
    pub redirect_to: Option<String>,
}

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
pub struct GoogleCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/google/",
    tags = ["Auth"],
    params(GoogleLoginQuery),
    responses((status = 303, description = "Redirects to Google sign-in")),
)]
pub async fn google_login(
    Extension(context): Extension<Context>,
    Query(query): Query<GoogleLoginQuery>,
) -> Response {
    let redirect_to = query
        .redirect_to
        .as_deref()
        .and_then(google_service::safe_redirect_path);
    match start_google_login_use_case::execute(&context) {
        Ok(start) => {
            let mut response = Redirect::to(&start.url).into_response();
            append_cookie(
                &mut response,
                google_service::google_cookie(
                    crate::constant::GOOGLE_STATE_COOKIE,
                    &start.state,
                    600,
                ),
            );
            if let Some(path) = redirect_to {
                append_cookie(
                    &mut response,
                    google_service::google_cookie(
                        crate::constant::GOOGLE_REDIRECT_COOKIE,
                        path,
                        600,
                    ),
                );
            }
            response
        }
        Err(error) => google_error_redirect(&error, redirect_to),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/google/callback/",
    tags = ["Auth"],
    params(GoogleCallbackQuery),
    responses((status = 200, description = "Sets auth cookies, then opens the app")),
)]
pub async fn google_callback(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Query(query): Query<GoogleCallbackQuery>,
) -> Response {
    let result = google_login_use_case::execute(
        &context,
        query.code.as_deref().unwrap_or_default(),
        query.state.as_deref().unwrap_or_default(),
        cookie_service::read_cookie(&headers, crate::constant::GOOGLE_STATE_COOKIE),
        &headers,
    )
    .await;
    let redirect_to =
        cookie_service::read_cookie(&headers, crate::constant::GOOGLE_REDIRECT_COOKIE)
            .and_then(google_service::safe_redirect_path);
    let mut response = match result {
        Ok(cookies) => {
            let target = redirect_to.unwrap_or("/");
            // A same-site hop so the SameSite=Strict auth cookies are sent on the next load.
            let mut response = Html(format!(
                r#"<!doctype html><meta name="color-scheme" content="light dark"><script>location.replace("{target}")</script><noscript><meta http-equiv="refresh" content="0;url={target}"></noscript>"#,
            ))
            .into_response();
            response.headers_mut().extend(cookies);
            response
        }
        Err(error) => google_error_redirect(&error, redirect_to),
    };
    for name in [
        crate::constant::GOOGLE_STATE_COOKIE,
        crate::constant::GOOGLE_REDIRECT_COOKIE,
    ] {
        append_cookie(&mut response, google_service::google_cookie(name, "", 0));
    }
    response
}

fn append_cookie(response: &mut Response, cookie: String) {
    if let Ok(value) = cookie.parse() {
        response.headers_mut().append(SET_COOKIE, value);
    }
}

fn google_error_redirect(error: &ErrorDTO, redirect_to: Option<&str>) -> Response {
    let code = if error.status == StatusCode::SERVICE_UNAVAILABLE {
        "google_unavailable"
    } else {
        "google_failed"
    };
    let mut url = format!("/auth/login?error={code}");
    if let Some(path) = redirect_to {
        url.push_str("&redirectTo=");
        url.extend(form_urlencoded::byte_serialize(path.as_bytes()));
    }
    Redirect::to(&url).into_response()
}
