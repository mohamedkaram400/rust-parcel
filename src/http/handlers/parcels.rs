use crate::models::{Parcel, User};
use laravel::http::{Created, Json};
use laravel::model::{create, update};
use laravel::prelude::Valid;
use laravel::prelude::*;
use laravel::str;

#[laravel::input(fills = Parcel)]
#[validate(anyone)]
pub struct StoreParcel {
    #[validate(required, max_length(255))]
    receiver_name: String,
    #[validate(required)]
    user_id: u64,
    #[transform(lowercase)]
    #[validate(required, email)]
    receiver_email: String,
    #[validate(required, max_length(255))]
    destination: String,
}

#[laravel::input(fills = Parcel)]
#[validate(anyone)]
pub struct UpdateParcel {
    #[validate(required)]
    receiver_name: String,
    #[validate(required)]
    user_id: u64,
    #[transform(lowercase)]
    #[validate(required, email)]
    receiver_email: String,
    #[validate(required, max_length(255))]
    destination: String,
}


pub async fn index(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<laravel::pagination::Paginator<Parcel>>> {
    let parcels = Parcel::query()
        .filter(Parcel::user_id.eq(user.id))
        .order_by(Parcel::id.desc())
        .paginate(15)
        .await?;

    Ok(Json(parcels))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreParcel>,
) -> laravel::Result<Created<Parcel>> {
    let parcel = create!(Parcel {
        user_id: user.id,
        tracking_code: tracking_code(),
        ..form
    })
    .await?;

    Ok(Created(parcel))
}

pub async fn show(parcel: Parcel) -> Json<Parcel> {
    Json(parcel)
}

pub async fn update(mut parcel: Parcel, Valid(form): Valid<UpdateParcel>) -> laravel::Result<Json<Parcel>> {
    update!(parcel {
        ..form
    })
    .await?;

    Ok(Json(parcel))
}

pub async fn delete(parcel: Parcel) -> laravel::Result<String> {
    parcel.delete().await?;

    Ok("Parcel deleted successfully" . to_string())
}




// Helpers
fn tracking_code() -> String {
    format!("PCL-{}", laravel::str::random(10).to_uppercase())
}