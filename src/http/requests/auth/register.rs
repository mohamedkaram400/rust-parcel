use laravel::hash::Password;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, min_length(10),
        regex(r"[^A-Za-z0-9]"))]
    pub password: Password,
}
