use std::marker::PhantomData;

use async_trait::async_trait;
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use thiserror::Error;
use uuid::Uuid;

use crate::resource::{ResourceID, ResourceSchema, ResourceSpec, ResourceState};

#[derive(Serialize, Deserialize, Error, Debug)]
pub enum LifecycleError {
    #[error("Transient error: {reason:?}, please retry")]
    Retryable { reason: String },
    #[error("Terminal error: {reason:?}, abort operation")]
    Terminal { reason: String },
    #[error("Resource already exists")]
    AlreadyExists,
    #[error("Resource not found")]
    NotFound,
    #[error("Invalid configuration: {msg:?}")]
    InvalidConfiguration { msg: String },
    #[error("Immutable fields cannot be modified: {fields:?}")]
    ImmutableFieldModification { fields: Vec<String> },
}

// The Lifecycle trait. This is defined per resource. It is NOT dyn compatible,
// because to be dyn compatible all functions must take self in some way
// because the functions must be called on a concrete object (rather than as
// class methods) in order for there to be somewhere to store the vtable. See
// https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility.
pub trait Lifecycle {
    type Context: Send + Sync;

    // If a user implements this trait using normal async functions, these
    // arguments will be stored within the Future object and therefore must be
    // `Send` so they can be sent between threads. Putting them as trait
    // bounds here makes it explicit and give the user better error messages.
    type Spec: Send + DeserializeOwned + Serialize + JsonSchema;
    type Id: Send + DeserializeOwned + Serialize + JsonSchema;

    // This is only ever returned after the last poll, so it does not need to
    // be `Send`.
    type State: DeserializeOwned + Serialize + JsonSchema;

    fn create(
        ctx: &Self::Context,
        idempotency_key: Uuid,
        spec: Self::Spec,
    ) -> impl Future<Output = Result<(Self::Id, Self::State), LifecycleError>> + Send;

    fn read(
        ctx: &Self::Context,
        id: Self::Id,
    ) -> impl Future<Output = Result<Self::State, LifecycleError>> + Send;

    fn update(
        ctx: &Self::Context,
        id: Self::Id,
        spec: Self::Spec,
    ) -> impl Future<Output = Result<Self::State, LifecycleError>> + Send;

    fn delete(
        ctx: &Self::Context,
        id: Self::Id,
    ) -> impl Future<Output = Result<(), LifecycleError>> + Send;

    /// state_to_spec exists to map the real values on the provider side back
    /// to the spec, so that we can meaningfully compare user intent with what
    /// is currently deployed, even when the schemas are different.
    fn state_to_spec(last_known_spec: Option<Self::Spec>, state: Self::State) -> Self::Spec;

    /// canonicalize returns a canonical version of the spec, normalizing any
    /// fields that might cause a diff.
    fn canonicalize(spec: Self::Spec) -> Self::Spec {
        spec
    }

    /// validate evaluates the `proposed_spec` with any provider specific
    /// rules. Optionally takes `last_known_spec` to catch immutable field
    /// modification errors.
    fn validate(
        _last_known_spec: &Option<Self::Spec>,
        _proposed_spec: &Self::Spec,
    ) -> Result<(), LifecycleError> {
        Ok(())
    }
}

// A dyn compatible version of the Lifecycle trait. This exists to allow us to
// store different user implementations as `Box<dyn LifecycleDynCompatible>` in
// the same HashMap. The thing that makes it dyn compatible is that the
// `async_trait` macro wraps all `Future` returns in `Box` so they are all the
// same size on the heap. Otherwise when calling a trait method, the caller
// would have no idea how big the `Future` the async function returns will be,
// and does not know how much space to allocate on the stack.
//
// This must be `Send` and `Sync` because it is used in the jsonrpsee server.
// `Send` because it is moved into the worker pool that handles requests, and
// `Sync` because multiple threads may share references to it.
//
// The generic argument C is a context object that implementers can use to
// hold state that is shared across multiple resources. All resource provider
// implementations must use the same context if they are in the same registry,
// so that the registry can pass that context dynamically at runtime to the
// chosen resource implementation.
#[async_trait]
pub trait LifecycleDynCompatible<C>: Send + Sync {
    async fn create(
        &self,
        ctx: &C,
        idempotency_key: Uuid,
        spec: ResourceSpec,
    ) -> Result<(ResourceID, ResourceState), LifecycleError>;

    async fn read(&self, ctx: &C, id: ResourceID) -> Result<ResourceState, LifecycleError>;

    async fn update(
        &self,
        ctx: &C,
        id: ResourceID,
        spec: ResourceSpec,
    ) -> Result<ResourceState, LifecycleError>;

    async fn delete(&self, ctx: &C, id: ResourceID) -> Result<(), LifecycleError>;

    fn schemas(&self) -> ResourceSchema;

    fn state_to_spec(
        &self,
        last_known_spec: Option<ResourceSpec>,
        state: ResourceState,
    ) -> Result<ResourceSpec, LifecycleError>;

    fn canonicalize(&self, spec: ResourceSpec) -> Result<ResourceSpec, LifecycleError>;

    fn validate(
        &self,
        last_known_spec: &Option<ResourceSpec>,
        proposed_spec: &ResourceSpec,
    ) -> Result<(), LifecycleError>;
}

// This function as the generic argument to PhantomData is a trick to make
// LifecycleWrapper<T> `Send` and `Sync` no matter what T's bounds are.
pub(crate) struct LifecycleWrapper<T>(pub PhantomData<fn() -> T>);

impl<T: Lifecycle> LifecycleWrapper<T> {
    fn decode<U: DeserializeOwned>(val: serde_json::Value) -> Result<U, LifecycleError> {
        serde_json::from_value(val).map_err(|err| LifecycleError::InvalidConfiguration {
            msg: err.to_string(),
        })
    }
    fn encode<U: Serialize>(val: U) -> Result<serde_json::Value, LifecycleError> {
        serde_json::to_value(val).map_err(|err| LifecycleError::Terminal {
            reason: format!("Failed to encode result: {err}"),
        })
    }
}

#[async_trait]
impl<T: Lifecycle> LifecycleDynCompatible<T::Context> for LifecycleWrapper<T> {
    async fn create(
        &self,
        ctx: &T::Context,
        idempotency_key: Uuid,
        spec: ResourceSpec,
    ) -> Result<(ResourceID, ResourceState), LifecycleError> {
        let (id, state) = T::create(ctx, idempotency_key, Self::decode(spec.0)?).await?;
        Ok((
            ResourceID(Self::encode(id)?),
            ResourceState(Self::encode(state)?),
        ))
    }

    async fn read(
        &self,
        ctx: &T::Context,
        id: ResourceID,
    ) -> Result<ResourceState, LifecycleError> {
        let state = T::read(ctx, Self::decode(id.0)?).await?;
        Ok(ResourceState(Self::encode(state)?))
    }

    async fn update(
        &self,
        ctx: &T::Context,
        id: ResourceID,
        spec: ResourceSpec,
    ) -> Result<ResourceState, LifecycleError> {
        let state = T::update(ctx, Self::decode(id.0)?, Self::decode(spec.0)?).await?;
        Ok(ResourceState(Self::encode(state)?))
    }

    async fn delete(&self, ctx: &T::Context, id: ResourceID) -> Result<(), LifecycleError> {
        T::delete(ctx, Self::decode(id.0)?).await
    }

    fn schemas(&self) -> ResourceSchema {
        ResourceSchema {
            id: schema_for!(T::Id).to_value(),
            spec: schema_for!(T::Spec).to_value(),
            state: schema_for!(T::State).to_value(),
        }
    }

    fn state_to_spec(
        &self,
        last_known_spec: Option<ResourceSpec>,
        state: ResourceState,
    ) -> Result<ResourceSpec, LifecycleError> {
        let last_known_spec = if let Some(last_known_spec) = last_known_spec {
            Some(Self::decode(last_known_spec.0)?)
        } else {
            None
        };
        let state = Self::decode(state.0)?;
        Ok(ResourceSpec(Self::encode(T::state_to_spec(
            last_known_spec,
            state,
        ))?))
    }

    fn canonicalize(&self, spec: ResourceSpec) -> Result<ResourceSpec, LifecycleError> {
        let spec = Self::decode(spec.0)?;
        Ok(ResourceSpec(Self::encode(T::canonicalize(spec))?))
    }

    fn validate(
        &self,
        last_known_spec: &Option<ResourceSpec>,
        proposed_spec: &ResourceSpec,
    ) -> Result<(), LifecycleError> {
        let last_known_spec = if let Some(last_known_spec) = last_known_spec {
            Some(Self::decode(last_known_spec.0.to_owned())?)
        } else {
            None
        };
        let proposed_spec = Self::decode(proposed_spec.0.to_owned())?;
        T::validate(&last_known_spec, &proposed_spec)
    }
}
