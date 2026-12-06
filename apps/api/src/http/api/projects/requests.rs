use crate::domain::projects::NewProject;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProject {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
}

impl From<StoreProject> for NewProject {
    fn from(form: StoreProject) -> Self {
        Self {
            name: form.name,
            description: form.description,
        }
    }
}
