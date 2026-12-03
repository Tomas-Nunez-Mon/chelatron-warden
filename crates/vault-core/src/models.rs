use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultMode {
    Personal,
    Company,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    It,
    Employee,
}

impl Role {
    pub fn can_view_entries(self) -> bool {
        true
    }

    pub fn can_create_entry(self) -> bool {
        true
    }

    pub fn can_add_password_version(self) -> bool {
        true
    }

    pub fn can_delete_entries(self) -> bool {
        matches!(self, Role::Owner | Role::It)
    }

    pub fn can_manage_users(self) -> bool {
        matches!(self, Role::Owner | Role::It)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSummary {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub role: Role,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

/// Metadata de una entrada de la bóveda.
/// Por requisito, username/title/url/notes no se encriptan;
/// solo las contraseñas en `PasswordVersion` están cifradas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEntry {
    pub id: Uuid,
    pub title: String,
    pub service_url: Option<String>,
    pub username: String,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordVersion {
    pub id: Uuid,
    pub entry_id: Uuid,
    pub version_number: i32,
    pub encrypted_password: String,
    pub nonce: String,
    pub is_current: bool,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerHealthResponse {
    pub status: String,
    pub version: String,
    pub initialized: bool,
    pub smtp_configured: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_permissions_match_requirements() {
        assert!(Role::Owner.can_delete_entries());
        assert!(Role::Owner.can_manage_users());
        assert!(Role::Owner.can_create_entry());

        assert!(Role::It.can_delete_entries());
        assert!(Role::It.can_manage_users());
        assert!(Role::It.can_create_entry());

        assert!(Role::Employee.can_view_entries());
        assert!(Role::Employee.can_create_entry());
        assert!(Role::Employee.can_add_password_version());
        assert!(!Role::Employee.can_delete_entries());
        assert!(!Role::Employee.can_manage_users());
    }
}
