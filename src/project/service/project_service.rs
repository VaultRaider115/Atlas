use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::project::{ProjectDTO, ProjectDTOCreate, ProjectDTOUpdate, ProjectModel, ProjectRepo};
use uuid::Uuid;

#[derive(Debug)]
pub struct ProjectService {
    pub service: Service<ProjectRepo>,
}

impl ProjectService {
    pub fn new(servicio: Service<ProjectRepo>) -> ProjectService {
        ProjectService { service: servicio }
    }
}

impl ServiceG for ProjectService {
    type Entity = ProjectDTO;
    type CreateData = ProjectDTOCreate;
    type UpdateData = ProjectDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(ProjectDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(ProjectDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        if data.name.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El nombre del proyecto es obligatorio",
            ));
        }
        if data.status.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El estado del proyecto es obligatorio",
            ));
        }

        let mut project = ProjectModel::new();
        project.set_organization_id(data.organization_id);
        project.set_name(data.name.trim());
        project.set_description(data.description);
        project.set_status(data.status.trim());

        self.service.repo().create(project).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        if data.name.is_none() && data.description.is_none() && data.status.is_none() {
            return Err(ServiceError::InvalidData("No hay campos para actualizar"));
        }

        let mut project = self.service.repo().get_by_id(id).await?;

        if let Some(name) = data.name {
            if name.trim().is_empty() {
                return Err(ServiceError::InvalidData(
                    "El nombre del proyecto es obligatorio",
                ));
            }
            project.set_name(name.trim());
        }
        if let Some(description) = data.description {
            project.set_description(Some(description));
        }
        if let Some(status) = data.status {
            if status.trim().is_empty() {
                return Err(ServiceError::InvalidData(
                    "El estado del proyecto es obligatorio",
                ));
            }
            project.set_status(status.trim());
        }

        self.service.repo().update(id, project).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}
