use laravel::hash;
use laravel::model::{create, update};
use laravel::http::Created;
use laravel::prelude::*;
use serde_json::json;
use laravel::str;
use crate::http::requests::auth::{Login, Register};

use crate::http::guards::hash_token;
use crate::models::User;

pub async fn register(Valid(form): Valid<Register>) -> laravel::Result<Created<serde_json::Value>> {
    let user = create!(User {
      name: &form.name,
      email: &form.email,
      password: &form.password,
    })
        .await?;
    Ok(Created(issue_token(user).await?))
}

pub async fn login(Valid(form): Valid<Login>) -> laravel::Result<Json<serde_json::Value>> {
    let user = User::first_where(User::email.eq(&form.email)).await?;

    match user {
        Some(user) if hash::check(&form.password, &user.password).await => {
            Ok(Json(issue_token(user).await?))
        }
        _ => Err(laravel::abort(401)),
    }
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}

pub async fn issue_token(mut user: User) -> laravel::Result<serde_json::Value> {
    let token = str::random(50);
    update!(user {api_token: hash_token(&token)}).await?;

    Ok(json!({ "token": token, "user": user }))
}