mod generator;
pub mod groups;
mod login;
mod mfa_verify;
mod not_found;
pub mod permissions;
mod register;
mod settings;
pub mod users;

pub use groups::GroupsPage;
pub use login::LoginPage;
pub use mfa_verify::MfaVerifyPage;
pub use not_found::NotFoundPage;
pub use permissions::PermissionsPage;
pub use register::RegisterPage;
pub use settings::SettingsPage;
pub use users::UsersPage;
