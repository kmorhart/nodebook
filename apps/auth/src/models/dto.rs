use axum::{Json, extract::{FromRequest, Request}, http::StatusCode, response::{IntoResponse, Response}};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use serde_with::skip_serializing_none;
use validator::Validate;

use crate::errors::AppError;

pub struct ValidatedJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = (StatusCode, ApiResponse<()>);

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(mut raw_value) = Json::<Value>::from_request(req, state)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    ApiResponse::<()>::err(&AppError::BadRequest("Invalid JSON", Some(e.to_string()))),
                )
            })?;

        transform_keys(&mut raw_value, to_snake_case);

        let value: T = serde_json::from_value(raw_value).map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                ApiResponse::<()>::err(&AppError::BadRequest("Invalid JSON", Some(e.to_string()))),
            )
        })?;

        value.validate().map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                ApiResponse::<()>::err(&AppError::BadRequest("Validation failed", Some(e.to_string()))),
            )
        })?;

        Ok(ValidatedJson(value))
    }
}

fn transform_keys(val: &mut Value, converter: fn(&str) -> String) {
    match val {
        Value::Object(map) => {
            let old_map = std::mem::take(map);
            for (k, mut v) in old_map {
                transform_keys(&mut v, converter);
                map.insert(converter(&k), v);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                transform_keys(item, converter);
            }
        }
        _ => {}
    }
}

fn to_camel_case(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut capitalize_next = false;
    for c in s.chars() {
        if c == '_' {
            capitalize_next = true;
        } else if capitalize_next {
            result.extend(c.to_uppercase());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }
    result
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::with_capacity(s.len() + 4);
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                result.push('_');
            }
            result.extend(c.to_lowercase());
        } else {
            result.push(c);
        }
    }
    result
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email(message = "Must be a valid email address"), length(min = 5, max = 254))]
    pub email: String,
    #[validate(length(min = 3, max = 20))]
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct LoginRequest {
    pub identifier: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct ApiResponse<T: Serialize> {
    pub message: String,
    pub data: Option<T>,
    pub error: Option<ErrorDetail>,
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        let mut value = serde_json::to_value(&self).unwrap_or(Value::Null);

        transform_keys(&mut value, to_camel_case);

        Json(value).into_response()
    }
}

impl<T: Serialize> Serialize for ApiResponse<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut root = Map::new();
        root.insert("message".to_string(), Value::String(self.message.clone()));

        if let Some(data) = &self.data {
            let mut val = serde_json::to_value(data).map_err(serde::ser::Error::custom)?;
            transform_keys(&mut val, to_camel_case);
            root.insert("data".to_string(), val);
        }

        if let Some(error) = &self.error {
            let mut val = serde_json::to_value(error).map_err(serde::ser::Error::custom)?;
            transform_keys(&mut val, to_camel_case);
            root.insert("error".to_string(), val);
        }

        Value::Object(root).serialize(serializer)
    }
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize)]
pub struct ErrorDetail {
    pub detail: Option<String>,
    pub error_message: Option<String>,
    pub trace: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(message: String, data: T) -> Self {
        Self {
            message: message,
            data: Some(data),
            error: None,
        }
    }
    pub fn err(app_error: &AppError) -> Self {
        let detail = app_error.detail();
        let error_message = app_error.error_message();
        let trace = app_error.trace();

        let error = if detail.is_none() && trace.is_none() {
            None
        } else {
            Some(ErrorDetail { detail, error_message, trace })
        };
        
        Self {
            message: app_error.message().to_string(),
            data: None,
            error: error,
        }
    }
}