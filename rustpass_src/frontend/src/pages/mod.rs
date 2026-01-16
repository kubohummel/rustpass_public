mod generator;
mod login;
mod not_found;
mod settings;
mod start;
pub mod users;
pub mod groups;
pub mod permissions;

pub use login::LoginPage;
pub use not_found::NotFoundPage;
pub use settings::SettingsPage;
pub use start::StartPage;
pub use users::UsersPage;
pub use groups::GroupsPage;
pub use permissions::PermissionsPage;
