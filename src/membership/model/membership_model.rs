use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct MembershipModel {
    id: Uuid,
    user_id: Uuid,
    organization_id: Uuid,
    role_id: Uuid,
}

impl MembershipModel {
    pub fn new() -> MembershipModel {
        MembershipModel {
            id: Uuid::new_v4(),
            user_id: Uuid::nil(),
            organization_id: Uuid::nil(),
            role_id: Uuid::nil(),
        }
    }

    pub fn get_id(&self) -> &Uuid {
        &self.id
    }

    pub fn get_user_id(&self) -> &Uuid {
        &self.user_id
    }

    pub fn set_user_id(&mut self, value: Uuid) {
        self.user_id = value;
    }

    pub fn get_organization_id(&self) -> &Uuid {
        &self.organization_id
    }

    pub fn set_organization_id(&mut self, value: Uuid) {
        self.organization_id = value;
    }

    pub fn get_role_id(&self) -> &Uuid {
        &self.role_id
    }

    pub fn set_role_id(&mut self, value: Uuid) {
        self.role_id = value;
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MembershipDTO {
    pub id: Uuid,
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub role_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MembershipDTOCreate {
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub role_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MembershipDTOUpdate {
    pub user_id: Option<Uuid>,
    pub organization_id: Option<Uuid>,
    pub role_id: Option<Uuid>,
}

impl From<MembershipModel> for MembershipDTO {
    fn from(membership: MembershipModel) -> Self {
        MembershipDTO {
            id: *membership.get_id(),
            user_id: *membership.get_user_id(),
            organization_id: *membership.get_organization_id(),
            role_id: *membership.get_role_id(),
        }
    }
}
