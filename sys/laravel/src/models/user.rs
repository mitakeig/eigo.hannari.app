use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Student,
    Admin,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    /// Sign-in name (`#[auth(username)]`). Not an email address: no real address is stored.
    #[auth(username)]
    pub login_name: String,
    /// Where the sign-in code is sent (Step 16). Optional, not unique (the student may use a
    /// parent's address). Set only from the server CLI; never shown or logged in full.
    #[serde(skip)]
    pub email: Option<String>,
    /// Whether signing in needs an emailed code. Set only from the server CLI.
    #[default]
    pub two_factor_enabled: bool,
    #[default]
    pub role: Role,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            login_name: fake.unique().user_name(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
