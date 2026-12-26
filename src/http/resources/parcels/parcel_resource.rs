use crate::models::Parcel;
use serde::Serialize;

#[derive(Serialize)]
pub struct ParcelResource {
    pub id: u64,
    pub tracking_code: String,
    pub receiver_name: String,
    pub receiver_email: String,
    pub destination: String,
    pub status: String,
}

impl From<Parcel> for ParcelResource {
    fn from(parcel: Parcel) -> Self {
        Self {
            id: parcel.id,
            tracking_code: parcel.tracking_code,
            receiver_name: parcel.receiver_name,
            receiver_email: parcel.receiver_email,
            destination: parcel.destination,
            status: parcel.status,
        }
    }
}
