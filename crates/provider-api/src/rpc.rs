use crate::provider::ProviderError;
use crate::registry::Registry;
use crate::resource::{ResourceID, ResourceSpec, ResourceState};
use jsonrpsee::http_client::{HttpClient, HttpClientBuilder};
use jsonrpsee::{
    proc_macros::rpc,
    server::{Server, ServerHandle},
};
use std::net::SocketAddr;
use std::time::Duration;
use uuid::Uuid;

#[rpc(client, server)]
trait Rpc {
    #[method(name = "create")]
    async fn create(
        &self,
        resource_type: String,
        idempotency_key: Uuid,
        spec: ResourceSpec,
    ) -> Result<(ResourceID, ResourceState), ProviderError>;

    #[method(name = "read")]
    async fn read(
        &self,
        resource_type: String,
        id: ResourceID,
    ) -> Result<ResourceState, ProviderError>;

    #[method(name = "update")]
    async fn update(
        &self,
        resource_type: String,
        id: ResourceID,
        spec: ResourceSpec,
    ) -> Result<ResourceState, ProviderError>;

    #[method(name = "delete")]
    async fn delete(&self, resource_type: String, id: ResourceID) -> Result<(), ProviderError>;

    #[method(name = "state_to_spec")]
    fn state_to_spec(
        &self,
        resource_type: String,
        last_known_spec: Option<ResourceSpec>,
        state: ResourceState,
    ) -> Result<ResourceSpec, ProviderError>;

    #[method(name = "canonicalize")]
    fn canonicalize(
        &self,
        resource_type: String,
        spec: ResourceSpec,
    ) -> Result<ResourceSpec, ProviderError>;

    #[method(name = "validate")]
    fn validate(
        &self,
        resource_type: String,
        last_known_spec: Option<ResourceSpec>,
        proposed_spec: ResourceSpec,
    ) -> Result<(), ProviderError>;
}

pub(crate) struct RegistryWithContext<C: Send + Sync> {
    pub(crate) ctx: C,
    pub(crate) registry: Registry<C>,
}

#[jsonrpsee::core::async_trait]
impl<C: Send + Sync + 'static> RpcServer for RegistryWithContext<C> {
    async fn create(
        &self,
        resource_type: String,
        idempotency_key: Uuid,
        spec: ResourceSpec,
    ) -> Result<(ResourceID, ResourceState), ProviderError> {
        Ok(self
            .registry
            .get(resource_type)?
            .create(&self.ctx, idempotency_key, spec)
            .await?)
    }

    async fn read(
        &self,
        resource_type: String,
        id: ResourceID,
    ) -> Result<ResourceState, ProviderError> {
        Ok(self
            .registry
            .get(resource_type)?
            .read(&self.ctx, id)
            .await?)
    }

    async fn update(
        &self,
        resource_type: String,
        id: ResourceID,
        spec: ResourceSpec,
    ) -> Result<ResourceState, ProviderError> {
        Ok(self
            .registry
            .get(resource_type)?
            .update(&self.ctx, id, spec)
            .await?)
    }

    async fn delete(&self, resource_type: String, id: ResourceID) -> Result<(), ProviderError> {
        Ok(self
            .registry
            .get(resource_type)?
            .delete(&self.ctx, id)
            .await?)
    }

    fn state_to_spec(
        &self,
        resource_type: String,
        last_known_spec: Option<ResourceSpec>,
        state: ResourceState,
    ) -> Result<ResourceSpec, ProviderError> {
        Ok(self
            .registry
            .get(resource_type)?
            .state_to_spec(last_known_spec, state)?)
    }

    fn canonicalize(
        &self,
        resource_type: String,
        spec: ResourceSpec,
    ) -> Result<ResourceSpec, ProviderError> {
        Ok(self.registry.get(resource_type)?.canonicalize(spec)?)
    }

    fn validate(
        &self,
        resource_type: String,
        last_known_spec: Option<ResourceSpec>,
        proposed_spec: ResourceSpec,
    ) -> Result<(), ProviderError> {
        Ok(self
            .registry
            .get(resource_type)?
            .validate(&last_known_spec, &proposed_spec)?)
    }
}

pub struct PluginServer {
    addr: SocketAddr,
    handle: ServerHandle,
}

impl PluginServer {
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn stop(&self) {
        self.handle.stop().expect("TODO: Error handling")
    }

    pub async fn stopped(self) {
        self.handle.stopped().await
    }
}

impl PluginServer {
    pub async fn serve<C: Send + Sync + 'static>(registry: Registry<C>, ctx: C) -> Self {
        let server = Server::builder()
            .build("127.0.0.1:0".parse::<SocketAddr>().unwrap())
            .await
            .unwrap();
        let addr = server.local_addr().unwrap();
        let handle = server.start(registry.with_context(ctx).into_rpc());
        Self { addr, handle }
    }
}

pub struct ProviderClient {
    client: HttpClient,
}

impl ProviderClient {
    pub fn new(server_url: &str) -> Self {
        Self {
            client: HttpClientBuilder::default()
                .request_timeout(Duration::from_millis(1000))
                .build(server_url)
                .unwrap(),
        }
    }

    pub async fn create(
        &self,
        resource_type: String,
        idempotency_key: Uuid,
        spec: ResourceSpec,
    ) -> Result<(ResourceID, ResourceState), ProviderError> {
        Ok(self
            .client
            .create(resource_type, idempotency_key, spec)
            .await?)
    }

    pub async fn read(
        &self,
        resource_type: String,
        id: ResourceID,
    ) -> Result<ResourceState, ProviderError> {
        Ok(self.client.read(resource_type, id).await?)
    }

    pub async fn update(
        &self,
        resource_type: String,
        id: ResourceID,
        spec: ResourceSpec,
    ) -> Result<ResourceState, ProviderError> {
        Ok(self.client.update(resource_type, id, spec).await?)
    }

    pub async fn delete(&self, resource_type: String, id: ResourceID) -> Result<(), ProviderError> {
        Ok(self.client.delete(resource_type, id).await?)
    }

    pub async fn state_to_spec(
        &self,
        resource_type: String,
        last_known_spec: Option<ResourceSpec>,
        state: ResourceState,
    ) -> Result<ResourceSpec, ProviderError> {
        Ok(self
            .client
            .state_to_spec(resource_type, last_known_spec, state)
            .await?)
    }

    pub async fn canonicalize(
        &self,
        resource_type: String,
        spec: ResourceSpec,
    ) -> Result<ResourceSpec, ProviderError> {
        Ok(self.client.canonicalize(resource_type, spec).await?)
    }

    pub async fn validate(
        &self,
        resource_type: String,
        last_known_spec: Option<ResourceSpec>,
        proposed_spec: ResourceSpec,
    ) -> Result<(), ProviderError> {
        Ok(self
            .client
            .validate(resource_type, last_known_spec, proposed_spec)
            .await?)
    }
}
