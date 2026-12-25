use crate::models::User;
use crate::http::requests::auth::{Login, Register};
use laravel::model::{create, update};
use serde_json::{json, Value};
use crate::http::guards::hash_token;
use laravel::{hash, str};

pub async fn register(form: Register) -> laravel::Result<Value> {
    let user = create!(User {
      name: &form.name,
      email: &form.email,
      password: &form.password,
    })
        .await?;
    issue_token(user).await
}


pub async fn login(form: Login) -> laravel::Result<Value> {
    let user = User::first_where(User::email.eq(&form.email)).await?;

    match user {
        Some(user) if hash::check(&form.password, &user.password).await => {
            issue_token(user).await
        }
        _ => Err(laravel::abort(401)),
    }
}


// Helpers
pub async fn issue_token(mut user: User) -> laravel::Result<serde_json::Value> {
    let token = str::random(50);

    update!(user {api_token: hash_token(&token)}).await?;

    Ok(json!({
        "token": token,
        "user": {
            "id": user.id,
            "name": user.name,
            "email": user.email
        }
    }))
}