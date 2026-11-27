use uuid::Uuid;

use crate::models::db::{UserUuid, Workspace};

pub fn check_ownership(user_uuid: &UserUuid, workspace: &Workspace) -> &'static str {
    if workspace.owner.as_bytes() == user_uuid.as_bytes() {
        return "owner";
    }
    
    let shares: Vec<UserUuid> = workspace.config.get("shares")
        .and_then(|shares| shares.as_array())
        .map(|shares| shares.iter().filter_map(|share| share.as_str().map(|s| UserUuid(Uuid::parse_str(s).unwrap_or_else(|_| Uuid::new_v4())))).collect())
        .unwrap_or_else(Vec::new);

    if shares.iter().any(|share| share.0 == user_uuid.0) {
        return "viewer";
    }

    "none"
}