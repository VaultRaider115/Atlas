use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct RoleModel {
    id: Uuid,
    organization_id: Uuid,
    name: String,
}

impl RoleModel {
    pub fn new() -> RoleModel {
        RoleModel {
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
pub struct RoleDTO {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RoleDTOCreate {
    pub organization_id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RoleDTOUpdate {
    pub name: Option<String>,
}

impl From<RoleModel> for RoleDTO {
    fn from(role: RoleModel) -> Self {
        RoleDTO {
            id: *role.get_id(),
            organization_id: *role.get_organization_id(),
            name: role.get_name().to_owned(),
        }
    }
}
