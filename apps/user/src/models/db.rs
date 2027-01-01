use std::{ops::Deref};

use chrono::{DateTime, Utc};
use sqlx::{Encode, FromRow, types::Json};
use serde::{ Serialize, Deserialize };
use uuid::Uuid;
use validator::Validate;


#[derive(sqlx::Type, Debug, Clone, Copy, Serialize, Deserialize)]
#[sqlx(transparent)]
pub struct UserUuid(pub Uuid);

impl Deref for UserUuid {
    type Target = Uuid;

    fn deref(&self, ) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserProfile {
    pub user_uuid: UserUuid,

    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub bio: Option<String>,
    pub showcase: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone, Validate, Serialize, Deserialize, FromRow, Encode)]
pub struct UserSettings {
    pub dark_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserData {
    pub user_uuid: UserUuid,

    pub settings: Json<UserSettings>,
    pub workspaces: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Validate)]
pub struct Workspace {
    pub ref_uuid: Uuid,
    pub visible: bool,

    pub title: String,
    pub description: String,
    pub owner: UserUuid,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,

    pub config: Json<serde_json::Value>,
    pub data: Json<serde_json::Value>,
}