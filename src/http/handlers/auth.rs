use laravel::http::Created;
use laravel::prelude::*;
use crate::http::requests::auth::{Login, Register};
use crate::services::auth_service;
use crate::models::User;

pub async fn register(Valid(form): Valid<Register>) -> laravel::Result<Created<serde_json::Value>> {
    let data = auth_service::register(form).await?;

    Ok(Created(data))
}

pub async fn login(Valid(form): Valid<Login>) -> laravel::Result<Json<serde_json::Value>> {
    let data = auth_service::login(form).await?;

    Ok(Json(data))
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}

