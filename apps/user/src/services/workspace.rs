use crate::errors::AppError;
use crate::models::db::{UserUuid, Workspace};
use crate::models::domain::WorkspaceClaim;
use crate::repositories::user_data::attach_workspace_to_user;
use crate::repositories::workspaces::{create_workspace, get_workspace, update_workspace};
use crate::util::permissions::{check_ownership};

use sqlx::PgPool;

pub struct WorkspaceService;

impl WorkspaceService {
    pub async fn create(postgres_pool: PgPool, user_uuid: UserUuid) -> Result<Workspace, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        let workspace: Workspace = create_workspace(&mut *tx, &user_uuid)
            .await?;

        attach_workspace_to_user(&mut *tx, &user_uuid, &workspace.ref_uuid).await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;
        Ok(workspace)
    }

    pub async fn update(postgres_pool: PgPool, workspace_claim: WorkspaceClaim, mut workspace: Workspace) -> Result<Workspace, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        workspace = update_workspace(&mut *tx, &workspace_claim, workspace)
            .await?;

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;
        
        Ok(workspace)
    }

    pub async fn get(postgres_pool: PgPool, workspace_claim: WorkspaceClaim) -> Result<Workspace, AppError> {
        let mut tx = postgres_pool.begin().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;


        let user_uuid: UserUuid = workspace_claim.user_uuid;
        let workspace: Workspace = get_workspace(&mut *tx, &workspace_claim.ref_uuid)
            .await?;

        let ownership = check_ownership(&user_uuid, &workspace);

        if ownership == "none" {
            return Err(AppError::Unauthorized("workspace.unauthorized", None));
        }

        tx.commit().await
            .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

        Ok(workspace)
    }
}