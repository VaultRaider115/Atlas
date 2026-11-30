use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::permission::{
    PermissionDTO, PermissionDTOCreate, PermissionDTOUpdate, PermissionModel, PermissionRepo,
};
use uuid::Uuid;

#[derive(Debug)]
pub struct PermissionService {
    pub service: Service<PermissionRepo>,
}

impl PermissionService {
    pub fn new(servicio: Service<PermissionRepo>) -> PermissionService {
        PermissionService { service: servicio }
    }
}

impl ServiceG for PermissionService {
    type Entity = PermissionDTO;
    type CreateData = PermissionDTOCreate;
    type UpdateData = PermissionDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(PermissionDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(PermissionDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        if data.name.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El nombre del permiso es obligatorio",
            ));
        }

        let mut permission = PermissionModel::new();
        permission.set_organization_id(data.organization_id);
        permission.set_name(data.name.trim());

        self.service.repo().create(permission).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        let name = data
            .name
            .ok_or(ServiceError::InvalidData("No hay campos para actualizar"))?;

        if name.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El nombre del permiso es obligatorio",
            ));
        }

        let mut permission = self.service.repo().get_by_id(id).await?;
        permission.set_name(name.trim());

        self.service.repo().update(id, permission).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}
