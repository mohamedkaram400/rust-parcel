use laravel::auth::RequestGuard;
use laravel::container::singleton;
use sha2::{Sha256, Digest};
use crate::models::User;
use laravel::http::Request;

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    // async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
    //     let Some(token) = request.bearer_token() else {
    //         tracing::warn!("API authentication: No bearer token received");
    //         return Ok(None);
    //     };
    //
    //     tracing::info!("API authentication: Bearer token received: {}", token);
    //
    //     let hash = hash_token(token);
    //
    //     tracing::info!("Hashed token: {}", hash);
    //
    //     let user = User::first_where(User::api_token.eq(hash)).await?;
    //
    //     tracing::info!(
    //     user_found = user.is_some(),
    //     "API authentication: Token lookup completed"
    // );
    //
    //     Ok(user)
    // }

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        User::first_where(User::api_token.eq(hash_token(token))).await
    }
}


pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}