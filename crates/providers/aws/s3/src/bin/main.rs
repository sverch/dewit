use aws_config::BehaviorVersion;
use clap::{Parser, Subcommand};
use provider_api::{PluginServer, Registry};
use s3::{AWSS3BucketProvider, AWSS3ProviderContext};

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

fn main() {
    let cli = Cli::parse();

    let registry = create_registry();

    match &cli.command {
        Commands::Schemas => {
            println!("{}", registry.schemas());
        }
        Commands::Serve => {
            let rt = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
            rt.block_on(run_server(registry));
        }
    }
}

fn create_registry() -> Registry<AWSS3ProviderContext> {
    let mut registry = Registry::<AWSS3ProviderContext>::default();
    registry
        .register::<AWSS3BucketProvider>("bucket")
        .expect("registered");
    registry
}

async fn run_server(registry: Registry<AWSS3ProviderContext>) {
    let sdk_config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let ctx = AWSS3ProviderContext::new(&sdk_config, "TODO_ACCOUNT_ID".into()).await;
    let server = PluginServer::serve(registry, ctx).await;
    println!("{}", server.addr());
    std::io::Write::flush(&mut std::io::stdout()).expect("Error flushing stdout");
    tokio::signal::ctrl_c()
        .await
        .expect("Error waiting for ctrl-c");
    server.stop();
    server.stopped().await;
}
