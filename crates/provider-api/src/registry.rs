use std::{collections::HashMap, marker::PhantomData};

use crate::{
    lifecycle::{Lifecycle, LifecycleDynCompatible, LifecycleWrapper},
    provider::ProviderError,
    resource::ResourceSchema,
    rpc::RegistryWithContext,
};

pub struct Registry<C: Send + Sync> {
    registry: HashMap<String, Box<dyn crate::lifecycle::LifecycleDynCompatible<C>>>,
}

// Need to manually implement Default here rather than using the derive macro,
// because the compiler applies the Default requirement to the generic
// parameter C when we use the macro. See
// https://github.com/rust-lang/rust/issues/26925.
impl<C: Send + Sync> Default for Registry<C> {
    fn default() -> Self {
        Self {
            registry: HashMap::new(),
        }
    }
}

// The context C must be `Send` and `Sync` because we are moving it into a
// registry that will be used by jsonrpsee. That means it will be moved into a
// worker pool (`Send`) and shared by multiple workers (`Sync`).
impl<C: Send + Sync> Registry<C> {
    pub(crate) fn with_context(self, ctx: C) -> RegistryWithContext<C> {
        RegistryWithContext {
            ctx,
            registry: self,
        }
    }

    // Here the 'static constraint means that the type T does not contain any
    // borrowed references, so we can safely move it into the map.
    //
    // The `where` type constraint ensures that the C associated with the type
    // we are registering matches the C of the registry.
    pub fn register<T>(&mut self, name: &str) -> Result<(), ProviderError>
    where
        T: Lifecycle<Context = C> + 'static,
    {
        if self.registry.contains_key(name) {
            return Err(ProviderError::DuplicateRegistration {
                resource_type: name.to_string(),
            });
        }
        self.registry.insert(
            name.to_string(),
            Box::new(LifecycleWrapper::<T>(PhantomData)),
        );
        Ok(())
    }

    pub(crate) fn get(
        &self,
        resource_type: String,
    ) -> Result<&dyn LifecycleDynCompatible<C>, ProviderError> {
        let provider = self
            .registry
            .get(&resource_type)
            .ok_or(ProviderError::UnsupportedResource { resource_type })?;
        Ok(provider.as_ref())
    }

    pub fn schemas(&self) -> String {
        let schemas: HashMap<String, ResourceSchema> = self
            .registry
            .iter()
            .map(|(name, resource)| (name.to_owned(), resource.schemas()))
            .collect();
        serde_json::to_string(&schemas).expect("schemas to string")
    }
}
