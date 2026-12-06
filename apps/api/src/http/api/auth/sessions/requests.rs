use laravel::hash::Password;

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

#[laravel::input]
#[validate(anyone)]
pub struct TokenRefresh {
    #[validate(required)]
    pub refresh_token: String,
}
