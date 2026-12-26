use laravel::http::{Created, Json};
use laravel::model::{update};
use laravel::prelude::*;
use serde_json::json;
use crate::models::{Parcel, ParcelPolicy, User};
use crate::services::parcel_service;
use crate::http::requests::parcels::{StoreParcel, UpdateParcel};
use crate::http::resources::parcels::ParcelResource;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<laravel::pagination::Paginator<Parcel>>> {
    let parcels = Parcel::query()
        .filter(Parcel::user_id.eq(user.id))
        .order_by(Parcel::id.desc())
        .paginate(15)
        .await?;

    Ok(Json(parcels))
    
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<StoreParcel>) -> laravel::Result<Created<ParcelResource>> {
    let parcel = parcel_service::store(user.id, form).await?;

    // Ok(Created(parcel))
    Ok(Created(ParcelResource::from(parcel)))
}

pub async fn show(Authenticated(user): Authenticated<User>, parcel: Parcel) -> laravel::Result<Json<Parcel>> {
    user.authorize(ParcelPolicy::view, &parcel).await?;
    Ok(Json(parcel))
}

pub async fn update(Authenticated(user): Authenticated<User>, mut parcel: Parcel, Valid(form): Valid<UpdateParcel>) -> laravel::Result<Json<Parcel>> {
    user.authorize(ParcelPolicy::update, &parcel).await?;

    update!(parcel {
        ..form
    })
    .await?;

    Ok(Json(parcel))
}

pub async fn delete(Authenticated(user): Authenticated<User>, parcel: Parcel) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(ParcelPolicy::delete, &parcel).await?;

    parcel.delete().await?;

    Ok(Json(json!({
        "message": "Parcel deleted successfully"
    })))
}


