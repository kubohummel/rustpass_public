mod generator;
pub mod groups;
mod login;
mod not_found;
pub mod permissions;
mod register;
mod settings;
mod start;
pub mod users;

pub use groups::GroupsPage;
pub use login::LoginPage;
pub use not_found::NotFoundPage;
pub use permissions::PermissionsPage;
pub use register::RegisterPage;
pub use settings::SettingsPage;
pub use start::StartPage;
pub use users::UsersPage;
