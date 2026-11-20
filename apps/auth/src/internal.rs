use std::env;
use axum::extract::{Path, State};
use axum::{Extension, Json};
use axum::http::{HeaderMap, StatusCode, header};
use axum_extra::extract::CookieJar;

use crate::AppState;
use crate::errors::AppError;
use crate::models::db::UserUuid;
use crate::models::dto::{ ApiResponse, LoginRequest, RegisterRequest, ValidatedJson };
use crate::models::domain::{ ClaimsPair, TokenPairPublic, UserPublic };
use crate::services::auth::AuthService;
use crate::services::mail::MailService;
use crate::util::cookies::{create_cookies};

pub async fn authenticate_internal_handler(
    State(app_state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Extension(user_uuid): Extension<UserUuid>,
) -> Result<(StatusCode, Json<ApiResponse<UserUuid>>), (StatusCode, Json<ApiResponse<()>>)> {
    Ok((StatusCode::OK, Json(ApiResponse::ok("User authenticated successfully".to_string(), user_uuid))))
}