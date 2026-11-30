use crate::user::{UserRepoError, UserServiceError};

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

impl IntoResponse for UserServiceError {
    fn into_response(self) -> Response {
        let status = match self {
            UserServiceError::Repository(UserRepoError::UserNotFound)
            | UserServiceError::Repository(UserRepoError::NoRowAffected) => StatusCode::NOT_FOUND,
            UserServiceError::Repository(UserRepoError::NoFieldsToUpdate) => {
                StatusCode::BAD_REQUEST
            }
            UserServiceError::Repository(UserRepoError::Database(_)) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
            UserServiceError::PasswordHash(_) => StatusCode::INTERNAL_SERVER_ERROR,
            UserServiceError::EmailEncryption(_) => StatusCode::INTERNAL_SERVER_ERROR,
            UserServiceError::EmailHMAC(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        status.into_response()
    }
}
