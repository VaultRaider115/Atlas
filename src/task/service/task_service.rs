use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::task::{TaskDTO, TaskDTOCreate, TaskDTOUpdate, TaskModel, TaskRepo};
use uuid::Uuid;

#[derive(Debug)]
pub struct TaskService {
    pub service: Service<TaskRepo>,
}

impl TaskService {
    pub fn new(servicio: Service<TaskRepo>) -> TaskService {
        TaskService { service: servicio }
    }
}

impl ServiceG for TaskService {
    type Entity = TaskDTO;
    type CreateData = TaskDTOCreate;
    type UpdateData = TaskDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(TaskDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(TaskDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        if data.title.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El título de la tarea es obligatorio",
            ));
        }
        if data.status.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El estado de la tarea es obligatorio",
            ));
        }

        let mut task = TaskModel::new();
        task.set_organization_id(data.organization_id);
        task.set_project_id(data.project_id);
        task.set_title(data.title.trim());
        task.set_description(data.description);
        task.set_status(data.status.trim());

        self.service.repo().create(task).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        if data.project_id.is_none()
            && data.title.is_none()
            && data.description.is_none()
            && data.status.is_none()
        {
            return Err(ServiceError::InvalidData("No hay campos para actualizar"));
        }

        let mut task = self.service.repo().get_by_id(id).await?;

        if let Some(project_id) = data.project_id {
            task.set_project_id(project_id);
        }
        if let Some(title) = data.title {
            if title.trim().is_empty() {
                return Err(ServiceError::InvalidData(
                    "El título de la tarea es obligatorio",
                ));
            }
            task.set_title(title.trim());
        }
        if let Some(description) = data.description {
            task.set_description(Some(description));
        }
        if let Some(status) = data.status {
            if status.trim().is_empty() {
                return Err(ServiceError::InvalidData(
                    "El estado de la tarea es obligatorio",
                ));
            }
            task.set_status(status.trim());
        }

        self.service.repo().update(id, task).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}
