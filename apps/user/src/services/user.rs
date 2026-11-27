use crate::errors::AppError;
use crate::models::db::{UserData, UserProfile, UserSettings, UserUuid};
use crate::models::domain::{UserProfilePrivate, UserProfilePublic, UserRegistration};
use crate::models::dto::{CreateUserInternalRequest, UpdateUserInternalRequest};
use crate::repositories::user_data::{create_user_data, get_user_settings, update_user_settings};
use crate::repositories::user_profile::{create_user_profile, get_user_profile, get_user_profile_by_uuid, update_user_profile};

use sqlx::PgPool;

pub struct UserService;

impl UserService {
    pub async fn create(postgres_pool: PgPool, payload: CreateUserInternalRequest) -> Result<UserData, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let user_registration = UserRegistration {
            uuid: payload.uuid,
            username: payload.username,
        };

        let profile: UserProfile = create_user_profile(&mut *tx, user_registration)
            .await?;

        let data: UserData = create_user_data(&mut *tx, profile)
            .await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;
        Ok(data)
    }

    pub async fn update(postgres_pool: PgPool, payload: UpdateUserInternalRequest) -> Result<UserProfile, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let user_registration = UserRegistration {
            uuid: payload.uuid,
            username: payload.username,
        };

        let profile: UserProfile = update_user_profile(&mut *tx, user_registration)
            .await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;
        Ok(profile)
    }

    pub async fn get(postgres_pool: PgPool, username: &str) -> Result<UserProfilePublic, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let profile: UserProfile = get_user_profile(&mut *tx, username)
            .await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;
        Ok(profile.into())
    }

    pub async fn me(postgres_pool: PgPool, user_uuid: UserUuid) -> Result<UserProfilePrivate, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let profile: UserProfile = get_user_profile_by_uuid(&mut *tx, &user_uuid)
            .await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        Ok(profile.into())
    }

    pub async fn save_settings(postgres_pool: PgPool, user_uuid: UserUuid, settings: UserSettings) -> Result<UserSettings, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let settings: UserSettings = update_user_settings(&mut *tx, &user_uuid, settings)
            .await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        Ok(settings)
    }

    pub async fn get_settings(postgres_pool: PgPool, user_uuid: UserUuid) -> Result<UserSettings, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let settings: UserSettings = get_user_settings(&mut *tx, &user_uuid)
            .await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        Ok(settings)
    }
}