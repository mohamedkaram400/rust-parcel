use crate::models::Parcel;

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

