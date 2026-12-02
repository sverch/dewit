use std::collections::HashMap;
use std::sync::Mutex;

use clap::{Parser, Subcommand};
use provider_api::{Lifecycle, LifecycleError};
use provider_api::{PluginServer, Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub struct DummyProvider;

pub struct DummyProviderContext {
    pub state: Mutex<HashMap<String, String>>,
}

impl DummyProviderContext {
    pub async fn new() -> Self {
        Self {
            state: Mutex::new(HashMap::new()),
        }
    }
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct DummyProviderSpec {
    pub name: String,
    pub value: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct DummyProviderState {
    // TODO: How do we map state to spec if this name isn't here?
    name: String,
    value: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct DummyProviderID {
    name: String,
}

impl Lifecycle for DummyProvider {
    type Context = DummyProviderContext;
    type Id = DummyProviderID;
    type Spec = DummyProviderSpec;
    type State = DummyProviderState;
    async fn create(
        ctx: &Self::Context,
        _idempotency_key: Uuid,
        spec: Self::Spec,
    ) -> Result<(Self::Id, Self::State), LifecycleError> {
        let mut state = ctx.state.lock().expect("not poisoned");
        state.insert(spec.name.clone(), spec.value.clone());
        Ok((
            Self::Id {
                name: spec.name.clone(),
            },
            Self::State {
                name: spec.name.clone(),
                value: spec.value.clone(),
            },
        ))
    }

    async fn read(ctx: &Self::Context, id: Self::Id) -> Result<Self::State, LifecycleError> {
        let state = ctx.state.lock().expect("not poisoned");
        if let Some(state) = state.get(&id.name) {
            Ok(Self::State {
                name: id.name,
                value: state.clone(),
            })
        } else {
            Err(LifecycleError::NotFound)
        }
    }
    async fn update(
        ctx: &Self::Context,
        id: Self::Id,
        spec: Self::Spec,
    ) -> Result<Self::State, LifecycleError> {
        let mut state = ctx.state.lock().expect("not poisoned");
        if state.remove(&id.name).is_some() {
            state.insert(spec.name.clone(), spec.value.clone());
            Ok(Self::State {
                name: spec.name.clone(),
                value: spec.value.clone(),
            })
        } else {
            Err(LifecycleError::NotFound)
        }
    }
    async fn delete(ctx: &Self::Context, id: Self::Id) -> Result<(), LifecycleError> {
        let mut state = ctx.state.lock().expect("not poisoned");
        state.remove(&id.name);
        Ok(())
    }

    fn state_to_spec(_last_known_spec: Option<Self::Spec>, state: Self::State) -> Self::Spec {
        Self::Spec {
            name: state.name,
            value: state.value,
        }
    }

    fn validate(
        last_known_spec: &Option<Self::Spec>,
        proposed_spec: &Self::Spec,
    ) -> Result<(), LifecycleError> {
        if let Some(last_known_spec) = last_known_spec
            && last_known_spec.name != proposed_spec.name
        {
            return Err(LifecycleError::ImmutableFieldModification {
                fields: vec!["name".to_string()],
            });
        }
        Ok(())
    }
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print all resource schemas
    Schemas,
    /// Run the plugin server
    Serve,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let registry = create_registry();

    match &cli.command {
        Commands::Schemas => {
            println!("{}", registry.schemas());
        }
        Commands::Serve => {
            run_server(registry).await;
        }
    }
}

fn create_registry() -> Registry<DummyProviderContext> {
    let mut registry = Registry::<DummyProviderContext>::default();
    registry
        .register::<DummyProvider>("dummy")
        .expect("registered");
    registry
}

async fn run_server(registry: Registry<DummyProviderContext>) {
    let ctx = DummyProviderContext::new().await;
    let server = PluginServer::serve(registry, ctx).await;
    println!("{}", server.addr());
    std::io::Write::flush(&mut std::io::stdout()).expect("Error flushing stdout");
    tokio::signal::ctrl_c()
        .await
        .expect("Error waiting for ctrl-c");
    server.stop();
    server.stopped().await;
}
