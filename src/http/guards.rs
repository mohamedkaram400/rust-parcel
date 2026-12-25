use laravel::auth::RequestGuard;
use laravel::container::singleton;
use sha2::{Sha256, Digest};
use crate::models::User;
use laravel::http::Request;

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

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