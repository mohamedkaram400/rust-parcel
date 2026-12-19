use crate::models::Parcel;

#[laravel::input(fills = Parcel)]
#[validate(authenticated)]
pub struct StoreParcel {
    #[validate(required, max_length(255))]
    receiver_name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    receiver_email: String,
    #[validate(required, max_length(255))]
    destination: String,
}
