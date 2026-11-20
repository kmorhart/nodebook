use axum::extract::{State};
use axum::{Extension, Json};
use axum::http::{StatusCode};
use axum_extra::extract::CookieJar;
use crate::AppState;
use crate::models::db::{UserUuid};
use crate::models::domain::{UserProfilePrivate, UserProfilePublic};
use crate::models::dto::{ ApiResponse, GetUserRequest, ValidatedJson };
use crate::services::user::UserService;

pub async fn root() -> &'static str {
    "User service is running, please specify a route to access the service."
}

pub async fn health_handler() -> &'static str {
    "running"
}

pub async fn search_handler(
    State(app_state): State<AppState>,
    jar: CookieJar,
    ValidatedJson(payload): ValidatedJson<GetUserRequest>,
) -> Result<(CookieJar, (StatusCode, Json<ApiResponse<UserProfilePublic>>)), (StatusCode, Json<ApiResponse<()>>)> {
    match UserService::get(app_state.db, &payload.username).await {
        Ok(profile) => {
            let response: ApiResponse<UserProfilePublic> = ApiResponse::ok("User profile retrieved successfully".to_string(), profile);

            Ok((jar, (StatusCode::OK, Json(response))))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}

pub async fn me_handler(
    State(app_state): State<AppState>,
    Extension(user_uuid): Extension<UserUuid>
) -> Result<(StatusCode, Json<ApiResponse<UserProfilePrivate>>), (StatusCode, Json<ApiResponse<()>>)> {
    match UserService::me(app_state.db, user_uuid).await {
        Ok(profile) => {
            let response: ApiResponse<UserProfilePrivate> = ApiResponse::ok("User profile retrieved successfully".to_string(), profile);

            Ok((StatusCode::OK, Json(response)))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}