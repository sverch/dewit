use aws_config::SdkConfig;
use aws_sdk_s3::Client;
use provider_api::{Lifecycle, LifecycleError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub struct AWSAccountContext {
    pub account_id: String,
}

pub struct AWSS3BucketProvider;

pub struct AWSS3ProviderContext {
    pub account: AWSAccountContext,
    pub client: Client,
}

impl AWSS3ProviderContext {
    pub async fn new(sdk_config: &SdkConfig, account_id: String) -> Self {
        AWSS3ProviderContext {
            account: AWSAccountContext { account_id },
            client: Client::new(sdk_config),
        }
    }
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct S3BucketSpec {
    pub name: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct S3BucketState {
    name: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct S3BucketID {
    name: String,
}

impl Lifecycle for AWSS3BucketProvider {
    type Context = AWSS3ProviderContext;
    type Id = S3BucketID;
    type Spec = S3BucketSpec;
    type State = S3BucketState;
    async fn create(
        ctx: &Self::Context,
        _idempotency_key: Uuid,
        spec: Self::Spec,
    ) -> Result<(Self::Id, Self::State), LifecycleError> {
        ctx.client
            .create_bucket()
            .bucket(&spec.name)
            .send()
            .await
            .map_err(|s| LifecycleError::Terminal {
                reason: s.to_string(),
            })?;
        Ok((
            Self::Id {
                name: spec.name.clone(),
            },
            Self::State {
                name: spec.name.clone(),
            },
        ))
    }

    async fn read(ctx: &Self::Context, id: Self::Id) -> Result<Self::State, LifecycleError> {
        ctx.client
            .head_bucket()
            .bucket(&id.name)
            .send()
            .await
            .map_err(|_| LifecycleError::NotFound)?;
        Ok(Self::State { name: id.name })
    }
    async fn update(
        ctx: &Self::Context,
        id: Self::Id,
        _spec: Self::Spec,
    ) -> Result<Self::State, LifecycleError> {
        ctx.client
            .head_bucket()
            .bucket(&id.name)
            .send()
            .await
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("NotFound") {
                    LifecycleError::NotFound
                } else {
                    LifecycleError::Terminal { reason: msg }
                }
            })?;
        Ok(Self::State { name: id.name })
    }
    async fn delete(ctx: &Self::Context, id: Self::Id) -> Result<(), LifecycleError> {
        ctx.client
            .delete_bucket()
            .bucket(&id.name)
            .send()
            .await
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("NotFound") {
                    LifecycleError::NotFound
                } else {
                    LifecycleError::Terminal { reason: msg }
                }
            })?;
        Ok(())
    }

    fn state_to_spec(_last_known_spec: Option<Self::Spec>, state: Self::State) -> Self::Spec {
        Self::Spec { name: state.name }
    }

    fn validate(
        last_known_spec: &Option<Self::Spec>,
        proposed_spec: &Self::Spec,
    ) -> Result<(), LifecycleError> {
        if let Some(last_known_spec) = last_known_spec
            && last_known_spec.name == proposed_spec.name
        {
            return Err(LifecycleError::ImmutableFieldModification {
                fields: vec!["name".to_string()],
            });
        }
        Ok(())
    }
}
