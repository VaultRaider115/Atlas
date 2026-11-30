use crate::common::{OrgState, ServiceG};
use crate::organization::{OrgDTO, OrgDTOCreate, OrgDTOUpdate, OrgServiceError};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(State(state): State<OrgState>) -> Result<Json<Vec<OrgDTO>>, OrgServiceError> {
    let orgs = state.service.get_all().await?;

    Ok(Json(orgs))
}

pub async fn get_by_id(
    State(state): State<OrgState>,
    Path(id): Path<Uuid>,
) -> Result<Json<OrgDTO>, OrgServiceError> {
    let org = state.service.get_by_id(id).await?;

    Ok(Json(org))
}

pub async fn create(
    State(state): State<OrgState>,
    Json(payload): Json<OrgDTOCreate>,
) -> Result<StatusCode, OrgServiceError> {
    state.service.create(payload).await?;

    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<OrgState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<OrgDTOUpdate>,
) -> Result<StatusCode, OrgServiceError> {
    state.service.update(id, payload).await?;

    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<OrgState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, OrgServiceError> {
    state.service.delete(id).await?;

    Ok(StatusCode::OK)
}
