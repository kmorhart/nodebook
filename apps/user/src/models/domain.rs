use crate::models::db::{ UserProfile, UserUuid }; 
use serde::{ Serialize, Deserialize };
use uuid::Uuid;


// Internal structs for actions describing user intent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRegistration {
    pub uuid: UserUuid,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceClaim {
    pub ref_uuid: Uuid,
    pub user_uuid: UserUuid,
}

// User-facing structs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfilePrivate {
    pub user_uuid: UserUuid,
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub bio: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfilePublic {
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub bio: Option<String>,
}

// Implementations for converting internal structs to public-facing structs
impl From<UserProfile> for UserProfilePrivate {
    fn from(internal: UserProfile) -> Self {
        Self {
            user_uuid: internal.user_uuid,
            username: internal.username,
            first_name: internal.first_name,
            last_name: internal.last_name,
            bio: internal.bio,
        }
    }
}

impl From<UserProfile> for UserProfilePublic {
    fn from(internal: UserProfile) -> Self {
        Self {
            username: internal.username,
            first_name: internal.first_name,
            last_name: internal.last_name,
            bio: internal.bio,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspacePreview {
    pub ref_uuid: Uuid,
    pub owner: UserUuid,
    pub title: String,
    pub description: Option<String>,
}