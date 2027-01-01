use crate::errors::AppError;
use crate::models::db::{UserData, UserProfile, UserSettings, UserUuid, Workspace};
use crate::models::domain::{UserProfilePrivate, UserProfilePublic, UserRegistration, WorkspacePreview};
use crate::models::dto::{CreateUserInternalRequest, UpdateUserInternalRequest};
use crate::repositories::user_data::{create_user_data, get_user_settings, get_user_workspaces, update_user_settings};
use crate::repositories::user_profile::{create_user_profile, get_user_profile, get_user_profile_by_uuid, update_user_profile};
use crate::repositories::workspaces::get_workspaces;

use sqlx::PgPool;
use uuid::Uuid;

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

    pub async fn get_workspaces(postgres_pool: PgPool, user_uuid: UserUuid) -> Result<Vec<WorkspacePreview>, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let workspace_uuids: Vec<Uuid> = get_user_workspaces(&mut *tx, &user_uuid).await?;

        let workspaces: Vec<Workspace> = get_workspaces(&mut *tx, &workspace_uuids).await?;

        let workspace_previews: Vec<WorkspacePreview> = workspaces.into_iter().map(|workspace| {
            WorkspacePreview {
                ref_uuid: workspace.ref_uuid,
                owner: workspace.owner,
                title: workspace.title,
                description: Some(workspace.description),
            }
        }).collect();

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        Ok(workspace_previews)
    }
}