use jsonrpsee::types::ErrorObjectOwned;
use serde::{Deserialize, Serialize};
use thiserror::Error;

impl From<ProviderError> for ErrorObjectOwned {
    fn from(err: ProviderError) -> Self {
        ErrorObjectOwned::owned(1000, err.to_string(), Some(err))
    }
}

#[derive(Serialize, Deserialize, Error, Debug)]
pub enum ProviderError {
    #[error("Lifecycle error: {0}")]
    LifecycleError(#[from] crate::lifecycle::LifecycleError),
    #[error("Received unsupported resource type: {resource_type:?}")]
    UnsupportedResource { resource_type: String },
    #[error("Attempted to register duplicate resource: {resource_type:?}")]
    DuplicateRegistration { resource_type: String },
}
