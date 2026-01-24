use crate::pages;
use crate::utils::api::{get_claims_from_token, get_token};
use uuid::Uuid;
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq, Eq, Debug)]
pub enum Route {
    #[at("/")]
    Start,

    #[at("/login")]
    Login,

    #[at("/mfa-verify/:mfa_session_token/:masked_email")]
    MfaVerify {
        mfa_session_token: String,
        masked_email: String,
    },

    #[at("/:realm_id/settings/:user_id")]
    Settings { realm_id: Uuid, user_id: Uuid },

    #[at("/:realm_id/users")]
    Users { realm_id: Uuid },

    #[at("/:realm_id/clients")]
    Clients { realm_id: Uuid },

    #[at("/:realm_id/admins")]
    Admins { realm_id: Uuid },

    #[at("/:realm_id/permissions")]
    Permissions { realm_id: Uuid },

    #[at("/register/:token")]
    Register { token: String },

    #[at("/register-success")]
    RegisterSuccess,

    #[at("/oidc-auth/:realm_id")]
    OidcAuth { realm_id: String },

    #[at("/oidc-login/:realm_id/:code")]
    OidcLogin { realm_id: String, code: String },

    #[at("/oidc-mfa-verify/:realm_id/:mfa_session_token/:masked_email")]
    OidcMfaVerify {
        realm_id: String,
        mfa_session_token: String,
        masked_email: String,
    },

    #[at("/forgot-password")]
    ForgotPassword,

    #[at("/reset-password/:token")]
    ResetPassword { token: String },

    #[at("/admin/register/:token")]
    AdminRegister { token: String },

    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(route: Route, admin_id: Uuid, realm_id: Uuid) -> Html {
    let token = get_token();

    match route {
        Route::Start => {
            if let Some(claims) = get_claims_from_token(&token) {
                return html! { <Redirect<Route> to={Route::Clients { realm_id: claims.realm_id }} /> };
            }
            html! { <Redirect<Route> to={Route::Login} /> }
        }
        Route::Login => html! { <pages::LoginPage /> },
        Route::MfaVerify {
            mfa_session_token,
            masked_email,
        } => {
            html! { <pages::MfaVerifyPage mfa_session_token={mfa_session_token} masked_email={masked_email} /> }
        }
        Route::Settings {
            realm_id: _,
            user_id: _,
        } => {
            html! { <pages::SettingsPage /> }
        }
        Route::Users { realm_id } => {
            html! { <pages::UsersPage admin_id={admin_id} realm_id={realm_id} /> }
        }
        Route::Clients { realm_id } => {
            html! { <pages::ClientsPage realm_id={realm_id} /> }
        }
        Route::Admins { realm_id } => {
            html! { <pages::AdminsPage current_admin_id={admin_id} current_realm_id={realm_id} /> }
        }
        Route::Permissions { realm_id } => {
            html! { <pages::PermissionsPage current_admin_id={admin_id} current_realm_id={realm_id} /> }
        }
        Route::Register { token } => {
            html! { <pages::RegisterPage token={token} realm_id={realm_id}  /> }
        }
        Route::RegisterSuccess => {
            html! { <pages::RegisterSuccessPage /> }
        }
        Route::OidcAuth { realm_id } => {
            html! { <pages::OidcAuthPage realm_id={realm_id} /> }
        }
        Route::OidcLogin { realm_id, code } => {
            html! { <pages::OidcLoginPage realm_id={realm_id} code={code} /> }
        }
        Route::OidcMfaVerify {
            realm_id,
            mfa_session_token,
            masked_email,
        } => {
            html! { <pages::OidcMfaVerifyPage realm_id={realm_id} mfa_session_token={mfa_session_token} masked_email={masked_email} /> }
        }
        Route::ForgotPassword => {
            html! { <pages::ForgotPasswordPage /> }
        }
        Route::ResetPassword { token } => {
            html! { <pages::ResetPasswordPage token={token} /> }
        }
        Route::AdminRegister { token } => {
            html! { <pages::AdminRegisterPage token={token} /> }
        }
        Route::NotFound => html! { <pages::NotFoundPage /> },
    }
}
