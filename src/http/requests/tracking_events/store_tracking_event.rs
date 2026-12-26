use crate::models::TrackingEvent;

#[laravel::input(fills = TrackingEvent)]
#[validate(authenticated)]
pub struct StoreTrackingEvent {
    #[validate(required, one_of(["created", "picked_up", "in_transit", "out_for_delivery", "delivered"]))]
    status: String,
    #[validate(required, max_length(255))]
    location: String,
}