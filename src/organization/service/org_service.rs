use crate::common::{Repository, Service, ServiceG};
use crate::organization::{OrgDTO, OrgDTOCreate, OrgDTOUpdate, OrgModel, OrgRepo, OrgRepoError};
use uuid::Uuid;

#[derive(Debug)]
pub struct OrgService {
    pub service: Service<OrgRepo>,
}

impl OrgService {
    pub fn new(servicio: Service<OrgRepo>) -> OrgService {
        OrgService { service: servicio }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OrgServiceError {
    #[error(transparent)]
    Repository(#[from] OrgRepoError),

    #[error("El nombre de la organización es obligatorio")]
    EmptyName,
}

impl ServiceG for OrgService {
    type Entity = OrgDTO;
    type CreateData = OrgDTOCreate;
    type UpdateData = OrgDTOUpdate;
    type Error = OrgServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(OrgDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(OrgDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        if data.name.trim().is_empty() {
            return Err(OrgServiceError::EmptyName);
        }

        let mut org = OrgModel::new();
        org.set_name(data.name.trim());
        org.set_status(data.status);

        self.service.repo().create(org).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        let mut org = OrgModel::new();

        if let Some(name) = data.name {
            if name.trim().is_empty() {
                return Err(OrgServiceError::EmptyName);
            }
            org.set_name(name.trim());
        }

        if let Some(status) = data.status {
            org.set_status(status);
        }

        self.service.repo().update(id, org).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}
