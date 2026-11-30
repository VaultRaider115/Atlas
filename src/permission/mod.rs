pub mod handler;
pub mod model;
pub mod repo;
pub mod routes;
pub mod service;

pub use crate::common::ServiceError;
pub use handler::permission_handler::{create, delete, get_all, get_by_id, update};
pub use model::permission_model::{
    PermissionDTO, PermissionDTOCreate, PermissionDTOUpdate, PermissionModel,
};
pub use repo::permission_repo::PermissionRepo;
pub use routes::permission_routes::PermissionRoutes;
pub use service::permission_service::PermissionService;
