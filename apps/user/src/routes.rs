use axum::extract::{Path, State};
use axum::{Extension, Json};
use axum::http::{StatusCode};
use axum_extra::extract::CookieJar;
use uuid::Uuid;
use crate::AppState;
use crate::models::db::{UserSettings, UserUuid, Workspace};
use crate::models::domain::{UserProfilePrivate, UserProfilePublic, WorkspaceClaim, WorkspacePreview};
use crate::models::dto::{ ApiResponse, ValidatedJson };
use crate::services::user::UserService;
use crate::services::workspace::WorkspaceService;

pub async fn root() -> &'static str {
    "User service is running, please specify a route to access the service."
}

pub async fn health_handler() -> &'static str {
    "running"
}

pub async fn search_handler(
    Path(username): Path<String>,
    State(app_state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, (StatusCode, Json<ApiResponse<UserProfilePublic>>)), (StatusCode, Json<ApiResponse<()>>)> {
    match UserService::get(app_state.db, &username).await {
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

pub async fn settings_get_handler(
    State(app_state): State<AppState>,
    Extension(user_uuid): Extension<UserUuid>
) -> Result<(StatusCode, Json<ApiResponse<UserSettings>>), (StatusCode, Json<ApiResponse<()>>)> {
    match UserService::get_settings(app_state.db, user_uuid).await {
        Ok(settings) => {
            let response: ApiResponse<UserSettings> = ApiResponse::ok("User settings retrieved successfully".to_string(), settings);

            Ok((StatusCode::OK, Json(response)))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}

pub async fn settings_post_handler(
    State(app_state): State<AppState>,
    Extension(user_uuid): Extension<UserUuid>,
    ValidatedJson(payload): ValidatedJson<UserSettings>,
) -> Result<(StatusCode, Json<ApiResponse<UserSettings>>), (StatusCode, Json<ApiResponse<()>>)> {
    match UserService::save_settings(app_state.db, user_uuid, payload).await {
        Ok(settings) => {
            let response: ApiResponse<UserSettings> = ApiResponse::ok("User settings updated successfully".to_string(), settings);

            Ok((StatusCode::OK, Json(response)))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}

pub async fn create_workspace_handler(
    State(app_state): State<AppState>,
    Extension(user_uuid): Extension<UserUuid>
) -> Result<(StatusCode, Json<ApiResponse<Workspace>>), (StatusCode, Json<ApiResponse<()>>)> {
    match WorkspaceService::create(app_state.db, user_uuid).await {
        Ok(workspace) => {
            let response: ApiResponse<Workspace> = ApiResponse::ok("Workspace created successfully".to_string(), workspace);

            Ok((StatusCode::OK, Json(response)))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}

#[axum::debug_handler]
pub async fn update_workspace_handler(
    Path(uuid): Path<String>,
    State(app_state): State<AppState>,
    Extension(user_uuid): Extension<UserUuid>,
    ValidatedJson(payload): ValidatedJson<Workspace>,
) -> Result<(StatusCode, Json<ApiResponse<Workspace>>), (StatusCode, Json<ApiResponse<()>>)> {
    if Uuid::parse_str(&uuid).unwrap() != payload.ref_uuid {
        let response = ApiResponse::err(&crate::errors::AppError::BadRequest("workspace.invalid_uuid", None));
        return Err((StatusCode::BAD_REQUEST, Json(response)));
    }

    let workspace_claim = WorkspaceClaim {
        ref_uuid: uuid.parse().map_err(|_| (StatusCode::BAD_REQUEST, Json(ApiResponse::err(&crate::errors::AppError::BadRequest("workspace.invalid_uuid", None)))))?,
        user_uuid,
    };

    match WorkspaceService::update(app_state.db, workspace_claim, payload).await {
        Ok(workspace) => {
            let response: ApiResponse<Workspace> = ApiResponse::ok("Workspace updated successfully".to_string(), workspace);

            Ok((StatusCode::OK, Json(response)))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}

pub async fn get_workspace_handler(
    Path(uuid): Path<String>,
    State(app_state): State<AppState>,
    Extension(user_uuid): Extension<UserUuid>
) -> Result<(StatusCode, Json<ApiResponse<Workspace>>), (StatusCode, Json<ApiResponse<()>>)> {
    let workspace_claim = WorkspaceClaim {
        ref_uuid: uuid.parse().map_err(|_| (StatusCode::BAD_REQUEST, Json(ApiResponse::err(&crate::errors::AppError::BadRequest("workspace.invalid_uuid", None)))))?,
        user_uuid,
    };

    match WorkspaceService::get(app_state.db, workspace_claim).await {
        Ok(workspace) => {
            let response: ApiResponse<Workspace> = ApiResponse::ok("Workspace retrieved successfully".to_string(), workspace);

            Ok((StatusCode::OK, Json(response)))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}

pub async fn get_workspaces_handler(
    State(app_state): State<AppState>,
    Extension(user_uuid): Extension<UserUuid>
) -> Result<(StatusCode, Json<ApiResponse<Vec<WorkspacePreview>>>), (StatusCode, Json<ApiResponse<()>>)> {
    match UserService::get_workspaces(app_state.db, user_uuid).await {
        Ok(workspaces) => {
            let response: ApiResponse<Vec<WorkspacePreview>> = ApiResponse::ok("Workspaces retrieved successfully".to_string(), workspaces);

            Ok((StatusCode::OK, Json(response)))
        }
        Err(e) => {
            let response = ApiResponse::err(&e);

            Err((e.status(), Json(response)))
        }
    }
}