use laravel::auth::Authenticated;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use crate::models::{Parcel, ParcelPolicy, TrackingEvent, User};
use crate::http::requests::tracking_events::StoreTrackingEvent;
use serde_json::json;


pub async fn store(Authenticated(user): Authenticated<User>, mut parcel: Parcel, Valid(form): Valid<StoreTrackingEvent>) -> laravel::Result<Created<TrackingEvent>> {
    user.authorize(ParcelPolicy::update, &parcel);

    let event = create!(TrackingEvent {
        parcel_id: parcel.id,
        ..form
    })
    .await?;

    update!(parcel {status: &event.status}).await?;

    Ok(Created((event)))
}

pub async fn show(Params(code): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let Some(parcel) = Parcel::first_where(Parcel::tracking_code.eq(code)).await? else {
        return Err(laravel::abort(404));
    };

    let events = parcel.events().order_by(TrackingEvent::id.desc()).get().await?;

    Ok(Json(json!({
        "tracking_code": parcel.tracking_code,
        "status": parcel.status,
        "destination": parcel.destination,
        "events": events.iter().map(|event| json! ({
            "status": event.status,
            "location": event.location,
            "at": event.created_at
        })).collect::<Vec<_>>(),
    })))
}