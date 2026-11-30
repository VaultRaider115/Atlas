use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct ProjectModel {
    id: Uuid,
    organization_id: Uuid,
    name: String,
    description: Option<String>,
    status: String,
}

impl ProjectModel {
    pub fn new() -> ProjectModel {
        ProjectModel {
            id: Uuid::new_v4(),
            organization_id: Uuid::nil(),
            name: String::new(),
            description: None,
            status: String::new(),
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

    pub fn get_description(&self) -> &Option<String> {
        &self.description
    }

    pub fn set_description(&mut self, value: Option<String>) {
        self.description = value;
    }

    pub fn get_status(&self) -> &str {
        &self.status
    }

    pub fn set_status(&mut self, value: &str) {
        self.status = value.to_owned();
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectDTO {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectDTOCreate {
    pub organization_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    #[serde(default = "default_status")]
    pub status: String,
}

fn default_status() -> String {
    "active".to_owned()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectDTOUpdate {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}

impl From<ProjectModel> for ProjectDTO {
    fn from(project: ProjectModel) -> Self {
        ProjectDTO {
            id: *project.get_id(),
            organization_id: *project.get_organization_id(),
            name: project.get_name().to_owned(),
            description: project.get_description().clone(),
            status: project.get_status().to_owned(),
        }
    }
}
