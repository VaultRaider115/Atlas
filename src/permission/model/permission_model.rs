use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct PermissionModel {
    id: Uuid,
    organization_id: Uuid,
    name: String,
}

impl PermissionModel {
    pub fn new() -> PermissionModel {
        PermissionModel {
            id: Uuid::new_v4(),
            organization_id: Uuid::nil(),
            name: String::new(),
        }
    }

    pub fn get_id(&self) -> &Uuid {
        &self.id
    }

    pub fn get_organization_id(&self) -> &Uuid {
        &self.organization_id
    }

    pub fn set_organization_id(&mut self, value: Uuid) {
        self.organization_id = value;
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, value: &str) {
        self.name = value.to_owned();
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PermissionDTO {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PermissionDTOCreate {
    pub organization_id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PermissionDTOUpdate {
    pub name: Option<String>,
}

impl From<PermissionModel> for PermissionDTO {
    fn from(permission: PermissionModel) -> Self {
        PermissionDTO {
            id: *permission.get_id(),
            organization_id: *permission.get_organization_id(),
            name: permission.get_name().to_owned(),
        }
    }
}
