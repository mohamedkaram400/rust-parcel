use crate::models::Parcel;

#[laravel::input(fills = Parcel)]
#[validate(anyone)]
pub struct UpdateParcel {
    #[validate(required)]
    receiver_name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    receiver_email: String,
    #[validate(required, max_length(255))]
    destination: String,
}
