use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::membership::{
    MembershipDTO, MembershipDTOCreate, MembershipDTOUpdate, MembershipModel, MembershipRepo,
};
use uuid::Uuid;

#[derive(Debug)]
pub struct MembershipService {
    pub service: Service<MembershipRepo>,
}

impl MembershipService {
    pub fn new(servicio: Service<MembershipRepo>) -> MembershipService {
        MembershipService { service: servicio }
    }
}

impl ServiceG for MembershipService {
    type Entity = MembershipDTO;
    type CreateData = MembershipDTOCreate;
    type UpdateData = MembershipDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(MembershipDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(MembershipDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        let mut membership = MembershipModel::new();
        membership.set_user_id(data.user_id);
        membership.set_organization_id(data.organization_id);
        membership.set_role_id(data.role_id);

        self.service.repo().create(membership).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        if data.user_id.is_none() && data.organization_id.is_none() && data.role_id.is_none() {
            return Err(ServiceError::InvalidData("No hay campos para actualizar"));
        }

        let mut membership = self.service.repo().get_by_id(id).await?;

        if let Some(user_id) = data.user_id {
            membership.set_user_id(user_id);
        }
        if let Some(organization_id) = data.organization_id {
            membership.set_organization_id(organization_id);
        }
        if let Some(role_id) = data.role_id {
            membership.set_role_id(role_id);
        }

        self.service.repo().update(id, membership).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}
