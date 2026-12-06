use laravel::hash::Password;

use crate::domain::identity::User;
use crate::domain::identity::accounts::NewUser;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
    #[validate(required, max_length(255))]
    pub device_name: String,
}

impl Registration {
    pub fn into_new_user(self) -> (NewUser, String) {
        let new_user = NewUser {
            name: self.name,
            email: self.email,
            password: self.password,
        };

        (new_user, self.device_name)
    }
}
