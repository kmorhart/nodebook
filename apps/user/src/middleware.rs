use std::env;

use axum::{
    Json, body::Body, extract::{MatchedPath, State}, http::{Request, Response, StatusCode}, middleware::Next, response::IntoResponse,
};
use axum_extra::extract::{CookieJar};
use reqwest::header::{COOKIE, SET_COOKIE};

use crate::{AppState, errors::AppError, models::{db::UserUuid, dto::ApiResponse}, util::cookies::parse_cookies};


const PUBLIC_ROUTES: &[&str] = &[];

pub async fn user_middleware(
    State(app_state): State<AppState>,
    jar: CookieJar,
    mut request: Request<Body>,
    next: Next
) -> Result<Response<Body>, (StatusCode, Json<ApiResponse<()>>)> {
    let matched_path = request.extensions().get::<MatchedPath>().unwrap();
    let route_pattern = matched_path.as_str();
    
    if PUBLIC_ROUTES.iter().any(|r| *r == route_pattern) {
        return Ok(next.run(request).await);
    }

    if jar.iter().next().is_none() {
        return Err((StatusCode::UNAUTHORIZED, Json(ApiResponse::err(&AppError::Unauthorized("auth.token_missing", None)))));
    }
    
    let cookie_header: String = jar
        .iter()
        .map(|cookie| format!("{}={}", cookie.name(), cookie.value()))
        .collect::<Vec<_>>()
        .join("; ");

    let auth_api_url = env::var("AUTH_API_URL").expect("AUTH_API_URL must be set");

    let res = app_state.auth_client.post(&format!("{}/internal/authenticate", auth_api_url))
        .header(COOKIE, cookie_header)
        .send()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::err(&AppError::Internal("Could not authenticate user", Some(e.to_string()))))))?
        .error_for_status()
        .map_err(|e| (StatusCode::UNAUTHORIZED, Json(ApiResponse::err(&AppError::Unauthorized("Could not authenticate user", Some(e.to_string()))))))?;

        let updated_jar = parse_cookies(jar, res.headers().get_all(SET_COOKIE)).await;

        let body = res.json::<ApiResponse<UserUuid>>()
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::err(&AppError::Internal("Could not parse user UUID", Some(e.to_string()))))))?;

        println!("User UUID from auth service: {:?}", body.data.unwrap());
        request.extensions_mut().insert(body.data.unwrap());

        let response = next.run(request).await;

        return Ok((updated_jar, response).into_response())
    }