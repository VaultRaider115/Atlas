use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::role::{RoleDTO, RoleDTOCreate, RoleDTOUpdate, RoleModel, RoleRepo};
use uuid::Uuid;

#[derive(Debug)]
pub struct RoleService {
    pub service: Service<RoleRepo>,
}

impl RoleService {
    pub fn new(servicio: Service<RoleRepo>) -> RoleService {
        RoleService { service: servicio }
    }
}

impl ServiceG for RoleService {
    type Entity = RoleDTO;
    type CreateData = RoleDTOCreate;
    type UpdateData = RoleDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(RoleDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(RoleDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        if data.name.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El nombre del rol es obligatorio",
            ));
        }

        let mut role = RoleModel::new();
        role.set_organization_id(data.organization_id);
        role.set_name(data.name.trim());

        self.service.repo().create(role).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        let name = data
            .name
            .ok_or(ServiceError::InvalidData("No hay campos para actualizar"))?;

        if name.trim().is_empty() {
            return Err(ServiceError::InvalidData(
                "El nombre del rol es obligatorio",
            ));
        }

        let mut role = self.service.repo().get_by_id(id).await?;
        role.set_name(name.trim());

        self.service.repo().update(id, role).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}
