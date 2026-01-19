use thiserror::Error;

#[derive(Debug, Error)]
pub enum GroupError {
    #[error("group already exists: {0}")]
    GroupAlreadyExists(String),

    #[error("group not found")]
    GroupNotFound,

    #[error("database query error: {0}")]
    DatabaseQueryError(#[from] tokio_postgres::Error),

    #[error("database connection error: {0}")]
    DatabaseConnectionError(#[from] deadpool_postgres::PoolError),
}
