pub mod handler;
pub mod model;
pub mod repo;
pub mod routes;
pub mod service;

pub use crate::common::ServiceError;
pub use handler::role_handler::{create, delete, get_all, get_by_id, update};
pub use model::role_model::{RoleDTO, RoleDTOCreate, RoleDTOUpdate, RoleModel};
pub use repo::role_repo::RoleRepo;
pub use routes::role_routes::RoleRoutes;
pub use service::role_service::RoleService;
