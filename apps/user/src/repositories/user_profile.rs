use crate::errors::AppError;
use crate::models::db::{ UserProfile, UserUuid };
use crate::models::domain::{ UserRegistration };


pub async fn create_user_profile<'a, E>(executor: E, state: UserRegistration) -> Result<UserProfile, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let profile = sqlx::query_as::<_, UserProfile>(
        r#"
        INSERT INTO user_profile (user_uuid, username)
        VALUES ($1, $2)
        RETURNING ref_uuid, user_uuid, username, first_name, last_name, bio
        "#,
    )
        .bind(state.uuid)
        .bind(state.username)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(profile)
}

pub async fn update_user_profile<'a, E>(executor: E, state: UserRegistration) -> Result<UserProfile, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let profile = sqlx::query_as::<_, UserProfile>(
        r#"
        UPDATE users_profile
        SET username = $2
        WHERE user_uuid = $1
        RETURNING ref_uuid, user_uuid, username, first_name, last_name, bio
        "#,
    )
        .bind(state.uuid)
        .bind(state.username)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(profile)
}

pub async fn get_user_profile<'a, E>(executor: E, username: &str) -> Result<UserProfile, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let profile = sqlx::query_as::<_, UserProfile>(
        r#"
        SELECT ref_uuid, user_uuid, username, first_name, last_name, bio
        FROM user_profile
        WHERE username = $1
        "#,
    )
        .bind(username)
        .fetch_one(executor)
        .await
        .map_err(|e| {
            if let sqlx::Error::RowNotFound = e {
                return AppError::NotFound("user.not_found", Some(e.to_string()));
            }
            AppError::Internal("general.internal", Some(e.to_string()))
        })?;

    Ok(profile)
}

pub async fn get_user_profile_by_uuid<'a, E>(executor: E, user_uuid: &UserUuid) -> Result<UserProfile, AppError>
where
    E: sqlx::Executor<'a, Database = sqlx::Postgres>,
{
    let profile = sqlx::query_as::<_, UserProfile>(
        r#"
        SELECT ref_uuid, user_uuid, username, first_name, last_name, bio
        FROM user_profile
        WHERE user_uuid = $1
        "#,
    )
        .bind(user_uuid)
        .fetch_one(executor)
        .await
        .map_err(|e| AppError::Internal("general.internal", Some(e.to_string())))?;

    Ok(profile)
}