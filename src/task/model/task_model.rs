use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct TaskModel {
    id: Uuid,
    organization_id: Uuid,
    project_id: Uuid,
    title: String,
    description: Option<String>,
    status: String,
}

impl TaskModel {
    pub fn new() -> TaskModel {
        TaskModel {
            id: Uuid::new_v4(),
            organization_id: Uuid::nil(),
            project_id: Uuid::nil(),
            title: String::new(),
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

    pub fn get_project_id(&self) -> &Uuid {
        &self.project_id
    }

    pub fn set_project_id(&mut self, value: Uuid) {
        self.project_id = value;
    }

    pub fn get_title(&self) -> &str {
        &self.title
    }

    pub fn set_title(&mut self, value: &str) {
        self.title = value.to_owned();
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
pub struct TaskDTO {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskDTOCreate {
    pub organization_id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    #[serde(default = "default_status")]
    pub status: String,
}

fn default_status() -> String {
    "pending".to_owned()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskDTOUpdate {
    pub project_id: Option<Uuid>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}

impl From<TaskModel> for TaskDTO {
    fn from(task: TaskModel) -> Self {
        TaskDTO {
            id: *task.get_id(),
            organization_id: *task.get_organization_id(),
            project_id: *task.get_project_id(),
            title: task.get_title().to_owned(),
            description: task.get_description().clone(),
            status: task.get_status().to_owned(),
        }
    }
}
