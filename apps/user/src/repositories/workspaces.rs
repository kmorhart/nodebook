use uuid::Uuid;

use crate::{errors::AppError, models::{db::{UserUuid, Workspace}, domain::WorkspaceClaim}};

pub async fn create_workspace<'a, E>(executor: E, context: &UserUuid) -> Result<Workspace, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let workspace = sqlx::query_as::<_, Workspace>(
        r#"
        INSERT INTO workspaces (owner)
        VALUES ($1)
        RETURNING ref_uuid, visible, owner, title, description, created_at, updated_at, owner, config, data
        "#,
    )
        .bind(context)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(workspace)
}

pub async fn update_workspace<'a, E>(executor: E, context: &WorkspaceClaim, state: Workspace) -> Result<Workspace, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let workspace = sqlx::query_as::<_, Workspace>(
        r#"
        UPDATE workspaces
        SET visible = $3, title = $4, description = $5, owner = $6, config = $7, data = $8
        WHERE ref_uuid = $1, owner = $2
        RETURNING ref_uuid, visible, owner, title, description, created_at, updated_at, config, data
        "#,
    )
        .bind(context.ref_uuid)
        .bind(context.user_uuid)
        .bind(state.visible)
        .bind(state.title)
        .bind(state.description)
        .bind(state.owner)
        .bind(state.config)
        .bind(state.data)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(workspace)
}

pub async fn get_workspace<'a, E>(executor: E, context: &Uuid) -> Result<Workspace, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let workspace = sqlx::query_as::<_, Workspace>(
        r#"
        SELECT ref_uuid, visible, owner, title, description, created_at, updated_at, config, data
        FROM workspaces
        WHERE ref_uuid = $1
        "#,
    )
        .bind(context)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(workspace)
}

pub async fn get_workspaces<'a, E>(executor: E, context: &Vec<Uuid>) -> Result<Vec<Workspace>, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let workspaces = sqlx::query_as::<_, Workspace>(
        r#"
        SELECT ref_uuid, visible, owner, title, description, created_at, updated_at, config, data
        FROM workspaces
        WHERE ref_uuid = ANY($1)
        "#,
    )
        .bind(context)
        .fetch_all(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(workspaces)
}