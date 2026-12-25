use crate::http::requests::parcels::StoreParcel;
use crate::models::Parcel;
use laravel::model::create;

pub async fn store(
    user_id: u64,
    form: StoreParcel,
) -> laravel::Result<Parcel> {
    let parcel = create!(Parcel {
        user_id,
        tracking_code: tracking_code(),
        ..form
    })
        .await?;

    Ok(parcel)
}

fn tracking_code() -> String {
    format!("PCL-{}", laravel::str::random(10).to_uppercase())
}