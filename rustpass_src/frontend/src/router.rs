use crate::models::user::UserRole;
use crate::pages;
use crate::utils::api::get_claims_from_token;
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

    #[at("/realm/:realm_id/change-credentials/:user_id")]
    ChangeCredentials { realm_id: Uuid, user_id: Uuid },

    #[at("/:realm_id/settings/:user_id")]
    Settings { realm_id: Uuid, user_id: Uuid },

    #[at("/:realm_id/users")]
    Users { realm_id: Uuid },
    
    #[at("/:realm_id/clients")]
    Clients { realm_id: Uuid },

    #[at("/:realm_id/groups")]
    Groups { realm_id: Uuid },

    #[at("/:realm_id/permissions")]
    Permissions { realm_id: Uuid },

    #[at("/register/:token")]
    Register { token: String },

    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(route: Route, admin_id: Uuid, realm_id: Uuid) -> Html {
    match route {
        Route::Start => {
            let token = web_sys::window()
                .and_then(|w| w.local_storage().ok().flatten())
                .and_then(|s| s.get_item("auth_token").ok().flatten());

            if let Some(t) = token
                && let Some(claims) = get_claims_from_token(&t)
            {
                return if matches!(claims.role, UserRole::Admin | UserRole::SystemAdmin) {
                    html! { <Redirect<Route> to={Route::Users { realm_id: claims.realm_id }} /> }
                } else {
                    html! { <Redirect<Route> to={Route::ChangeCredentials {
                        realm_id: claims.realm_id,
                        user_id: claims.sub
                    }} /> }
                };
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
        Route::ChangeCredentials { realm_id, user_id } => {
            html! { <pages::ChangeCredentialsPage realm_id={realm_id} user_id={user_id} /> }
        }
        Route::Settings {
            realm_id: _,
            user_id: _,
        } => {
            html! { <pages::SettingsPage /> }
        }
        Route::Users { realm_id } => {
            html! { <pages::UsersPage current_admin_id={admin_id} current_realm_id={realm_id} /> }
        }
        Route::Clients { realm_id } => {
            html! { <pages::ClientsPage current_realm_id={realm_id} /> }
        }
        Route::Groups { realm_id } => {
            html! { <pages::GroupsPage current_admin_id={admin_id} current_realm_id={realm_id} /> }
        }
        Route::Permissions { realm_id } => {
            html! { <pages::PermissionsPage current_admin_id={admin_id} current_realm_id={realm_id} /> }
        }
        Route::Register { token } => {
            html! { <pages::RegisterPage token={token} realm_id={realm_id}  /> }
        }
        Route::NotFound => html! { <pages::NotFoundPage /> },
    }
}
