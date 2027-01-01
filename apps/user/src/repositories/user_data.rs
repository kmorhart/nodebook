use sqlx::types::Json;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::db::{ UserData, UserProfile, UserSettings, UserUuid };


pub async fn create_user_data<'a, E>(executor: E, state: UserProfile) -> Result<UserData, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let data = sqlx::query_as::<_, UserData>(
        r#"
        INSERT INTO user_data (user_uuid)
        VALUES ($1)
        RETURNING user_uuid, settings, workspaces
        "#,
    )
        .bind(state.user_uuid)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(data)
}

pub async fn update_user_settings<'a, E>(executor: E, context: &UserUuid, state: UserSettings) -> Result<UserSettings, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let settings = sqlx::query_as::<_, UserSettings>(
        r#"
        UPDATE user_data
        SET settings = $2
        WHERE user_uuid = $1
        RETURNING settings
        "#,
    )
        .bind(context)
        .bind(Json::from(state))
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(settings)
}

pub async fn get_user_settings<'a, E>(executor: E, context: &UserUuid) -> Result<UserSettings, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let settings = sqlx::query_as::<_, UserSettings>(
        r#"
        SELECT settings
        FROM user_data
        WHERE user_uuid = $1
        "#,
    )
        .bind(context)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(settings)
}

pub async fn attach_workspace_to_user<'a, E>(executor: E, context: &UserUuid, state: &Uuid) -> Result<(), AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    sqlx::query(
        r#"
        UPDATE user_data
        SET workspaces = array_append(workspaces, $2)
        WHERE user_uuid = $1
        "#,
    )
        .bind(context)
        .bind(state)
        .execute(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(())
}

pub async fn get_user_workspaces<'a, E>(executor: E, context: &UserUuid) -> Result<Vec<Uuid>, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let workspaces = sqlx::query_as::<_, (Vec<Uuid>,)>(
        r#"
        SELECT workspaces
        FROM user_data
        WHERE user_uuid = $1
        "#,
    )
        .bind(context)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(workspaces.0)
}