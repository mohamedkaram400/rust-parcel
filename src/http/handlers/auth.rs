use laravel::hash::{self, Password};
use laravel::model::{create, update};
use laravel::http::Created;
use laravel::prelude::*;
use serde_json::json;
use laravel::str;

use crate::http::guards::hash_token;
use crate::models::User;
#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, min_length(10),
        regex(r"[^A-Za-z0-9]"))]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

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