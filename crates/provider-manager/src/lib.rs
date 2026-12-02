use std::{
    collections::HashMap,
    net::{AddrParseError, SocketAddr},
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use provider_api::{ProviderClient, ProviderError, ResourceID, ResourceSpec, ResourceState};
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt, BufReader},
    process::{Child, Command},
    time::error::Elapsed,
};

use thiserror::Error;
use uuid::Uuid;

use crate::ProviderManagerError::ProviderNotFound;

#[derive(Error, Debug)]
pub enum ProviderManagerError {
    #[error("Provider not found: {0}")]
    ProviderNotFound(String),
    #[error("Provider error: {0}")]
    ProviderError(#[from] ProviderError),
    #[error("I/O Error: {0}")]
    IOError(#[from] std::io::Error),
    #[error("Address Parsing Error: {0}")]
    AddrParseError(#[from] AddrParseError),
    #[error("Timeout waiting for provider: {0}")]
    Timeout(#[from] Elapsed),
    #[error("Plugin prematurely exited")]
    PrematureExit,
}

pub struct LoadedProvider {
    client: ProviderClient,
    _child: Child,
}

impl LoadedProvider {
    async fn get_server_url<T: AsyncBufRead + Unpin>(
        reader: &mut T,
    ) -> Result<String, ProviderManagerError> {
        let mut reader = reader.lines();
        tokio::time::timeout(Duration::from_secs(30), async {
            while let Some(line) = reader.next_line().await? {
                if line.trim().is_empty() {
                    continue;
                }
                let addr = line.trim().parse::<SocketAddr>()?;
                return Ok(format!("http://{}", addr));
            }
            Err(ProviderManagerError::PrematureExit)
        })
        .await?
    }

    pub async fn load(path: impl AsRef<Path>) -> Result<Self, ProviderManagerError> {
        let mut command = Command::new(path.as_ref());
        command.arg("serve");
        command.stdout(Stdio::piped());
        command.stderr(Stdio::inherit());
        command.stdin(Stdio::null());
        // TODO: Implement a clean plugin shutdown process
        command.kill_on_drop(true);
        let mut child = command.spawn()?;
        let stdout = child.stdout.take().unwrap();
        let mut reader = BufReader::new(stdout);
        let server_url = Self::get_server_url(&mut reader).await?;
        Ok(Self {
            client: ProviderClient::new(&server_url),
            _child: child,
        })
    }

    pub fn client(&self) -> &ProviderClient {
        &self.client
    }
}

#[derive(Serialize, Deserialize)]
pub struct ProviderConfig {
    pub providers: HashMap<String, PathBuf>,
}

pub struct ProviderRegistry {
    providers: HashMap<String, LoadedProvider>,
}

pub struct FullyQualifiedResource {
    pub name: String,
    pub provider: String,
}

impl ProviderRegistry {
    pub async fn load_all(config: ProviderConfig) -> Result<Self, ProviderManagerError> {
        let mut providers = HashMap::new();
        for (name, path) in config.providers.into_iter() {
            let provider = LoadedProvider::load(path).await?;
            providers.insert(name, provider);
        }
        Ok(Self { providers })
    }

    fn get_client(&self, name: &str) -> Result<&ProviderClient, ProviderManagerError> {
        let provider = self
            .providers
            .get(name)
            .ok_or_else(|| ProviderNotFound(name.to_string()))?;
        Ok(provider.client())
    }

    pub async fn create(
        &self,
        resource: &FullyQualifiedResource,
        idempotency_key: Uuid,
        spec: ResourceSpec,
    ) -> Result<(ResourceID, ResourceState), ProviderManagerError> {
        Ok(self
            .get_client(&resource.provider)?
            .create(resource.name.clone(), idempotency_key, spec)
            .await?)
    }

    pub async fn read(
        &self,
        resource: &FullyQualifiedResource,
        id: ResourceID,
    ) -> Result<ResourceState, ProviderManagerError> {
        Ok(self
            .get_client(&resource.provider)?
            .read(resource.name.clone(), id)
            .await?)
    }

    pub async fn update(
        &self,
        resource: &FullyQualifiedResource,
        id: ResourceID,
        spec: ResourceSpec,
    ) -> Result<ResourceState, ProviderManagerError> {
        Ok(self
            .get_client(&resource.provider)?
            .update(resource.name.clone(), id, spec)
            .await?)
    }

    pub async fn delete(
        &self,
        resource: &FullyQualifiedResource,
        id: ResourceID,
    ) -> Result<(), ProviderManagerError> {
        Ok(self
            .get_client(&resource.provider)?
            .delete(resource.name.clone(), id)
            .await?)
    }

    pub async fn state_to_spec(
        &self,
        resource: &FullyQualifiedResource,
        last_known_spec: Option<ResourceSpec>,
        state: ResourceState,
    ) -> Result<ResourceSpec, ProviderManagerError> {
        Ok(self
            .get_client(&resource.provider)?
            .state_to_spec(resource.name.clone(), last_known_spec, state)
            .await?)
    }

    pub async fn canonicalize(
        &self,
        resource: &FullyQualifiedResource,
        spec: ResourceSpec,
    ) -> Result<ResourceSpec, ProviderManagerError> {
        Ok(self
            .get_client(&resource.provider)?
            .canonicalize(resource.name.clone(), spec)
            .await?)
    }

    pub async fn validate(
        &self,
        resource: &FullyQualifiedResource,
        last_known_spec: Option<ResourceSpec>,
        proposed_spec: ResourceSpec,
    ) -> Result<(), ProviderManagerError> {
        Ok(self
            .get_client(&resource.provider)?
            .validate(resource.name.clone(), last_known_spec, proposed_spec)
            .await?)
    }
}
