use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct OrgModel {
    id: Uuid,
    name: String,
    status: Option<bool>,
}

impl OrgModel {
    pub fn new() -> OrgModel {
        OrgModel {
            id: Uuid::new_v4(),
            name: String::new(),
            status: None,
        }
    }

    pub fn get_id(&self) -> &Uuid {
        &self.id
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, value: &str) {
        self.name = value.to_owned();
    }

    pub fn get_status(&self) -> Option<bool> {
        self.status
    }

    pub fn set_status(&mut self, value: bool) {
        self.status = Some(value);
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrgDTO {
    pub id: Uuid,
    pub name: String,
    pub status: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrgDTOCreate {
    pub name: String,
    #[serde(default = "default_status")]
    pub status: bool,
}

fn default_status() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrgDTOUpdate {
    pub name: Option<String>,
    pub status: Option<bool>,
}

impl From<OrgModel> for OrgDTO {
    fn from(org: OrgModel) -> Self {
        OrgDTO {
            id: *org.get_id(),
            name: org.get_name().to_owned(),
            status: org.get_status().unwrap_or(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OrgDTOCreate;

    #[test]
    fn create_defaults_to_active() {
        let data: OrgDTOCreate = serde_json::from_str(r#"{"name":"Acme"}"#).unwrap();

        assert!(data.status);
    }
}
