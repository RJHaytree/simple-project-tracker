use laravel::hash::Password;

use crate::domain::identity::{NewUser, User};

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

#[laravel::input]
#[validate(anyone)]
pub struct TokenRefresh {
    #[validate(required)]
    pub refresh_token: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[validate(required, max_length(255))]
    pub device_name: String,
}
