use app::models::{Parcel, User};
use laravel::testing::prelude::*;
use laravel_rust_api_tokens::HasApiTokens;
use serde_json::json;

async fn token_for(user: &User) -> laravel::Result<String> {
    let issued = user.create_token("testing").every_ability().await?;

    Ok(issued.plain_text_token.expose().to_string())
}

#[laravel::test]
async fn guests_are_refused(app: Application) {
    app.get("/api/parcels").await.assert_unauthorized();

    app.post("/api/parcels")
        .json(json!({
            "receiver_name": "Dana Whitfield",
            "receiver_email": "dana@example.com",
            "destination": "12 Harbour Road, Valletta",
        }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn a_user_creates_a_parcel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_for(&user).await?;

    app.post("/api/parcels")
        .token(&token)
        .json(json!({
            "receiver_name": "Dana Whitfield",
            "receiver_email": "Dana@Example.com",
            "destination": "12 Harbour Road, Valletta",
        }))
        .await
        .assert_created();

    let parcel = Parcel::query()
        .filter(Parcel::receiver_email.eq("dana@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(parcel.user_id, user.id);
    assert_eq!(parcel.status, "created");
    assert_eq!(parcel.tracking_code.len(), "PCL-".len() + 10);

    Ok(())
}

#[laravel::test]
async fn store_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_for(&user).await?;

    app.post("/api/parcels")
        .token(&token)
        .json(json!({
            "receiver_name": "",
            "receiver_email": "not-an-email",
        }))
        .await
        .assert_invalid(&["receiver_name", "receiver_email", "destination"]);

    Ok(())
}

#[laravel::test]
async fn a_user_lists_only_their_parcels(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    Parcel::factory().for_(Parcel::user, &user).count(2).create().await?;
    Parcel::factory().for_(Parcel::user, &other).create().await?;
    let token = token_for(&user).await?;

    app.get("/api/parcels")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);

    Ok(())
}
