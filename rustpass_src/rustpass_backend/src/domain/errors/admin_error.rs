use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AdminError {
    #[error("admin not found: {0}")]
    AdminNotFound(Uuid),

    #[error("realm not found: {0}")]
    RealmNotFound(Uuid),

    #[error("database query error: {0}")]
    DatabaseQueryError(#[from] tokio_postgres::Error),

    #[error("database connection error: {0}")]
    DatabaseConnectionError(#[from] deadpool_postgres::PoolError),
}
