use crate::common::{OrgState, Route};
use crate::organization::{create, delete as delete_org, get_all, get_by_id, update};
use axum::{Router, routing::get};

pub struct OrgRoutes;

impl Route for OrgRoutes {
    type State = OrgState;

    fn routes() -> Router<Self::State> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_by_id).patch(update).delete(delete_org))
    }
}
