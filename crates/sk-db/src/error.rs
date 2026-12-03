use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("Data tidak ditemukan: {0}")]
    NotFound(String),

    #[error("Konversi data gagal: {0}")]
    Conversion(String),

    #[error("Operasi dibatalkan: {0}")]
    OperationFailed(String),
}
