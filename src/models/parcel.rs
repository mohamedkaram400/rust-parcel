use crate::models::{TrackingEvent, User};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::auth::policy;

#[model]
pub struct Parcel {
    pub id: u64,
    pub user_id: u64,
    pub tracking_code: String,
    pub receiver_name: String,
    pub receiver_email: String,
    pub destination: String,
    #[default]
    pub status: String,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[has_many]
    pub events: HasMany<TrackingEvent>,
}

#[factory(Parcel)]
pub struct ParcelFactory;

impl ParcelFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Parcel> {
        create!(Parcel {
            user: User::factory(),
            tracking_code: format!("PCL-{}", fake.unique().alphanumeric(10).to_uppercase()),
            receiver_name: fake.name(),
            receiver_email: fake.unique().email(),
            destination: format!("{}, {}", fake.street_address(), fake.city()),
        })
    }
}



// Policy

pub struct ParcelPolicy;

#[policy]
impl ParcelPolicy {
    pub fn view(user: &User, parcel: &Parcel) -> bool {
        user.id == parcel.user_id
    }

    pub fn update(user: &User, parcel: &Parcel) -> bool {
        user.id == parcel.user_id
    }

    pub fn delete(user: &User, parcel: &Parcel) -> bool {
        user.id == parcel.user_id
    }

}