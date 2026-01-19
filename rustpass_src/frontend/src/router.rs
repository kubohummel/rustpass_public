use uuid::Uuid;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages;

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

    #[at("/settings")]
    Settings,

    #[at("/users")]
    Users,

    #[at("/groups")]
    Groups,

    #[at("/permissions")]
    Permissions,

    #[at("/register/:token")]
    Register { token: String },

    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(route: Route, admin_id: Uuid, realm_id: Uuid) -> Html {
    match route {
        Route::Start => html! { <pages::StartPage /> },
        Route::Login => html! { <pages::LoginPage /> },
        Route::MfaVerify {
            mfa_session_token,
            masked_email,
        } => {
            html! { <pages::MfaVerifyPage mfa_session_token={mfa_session_token} masked_email={masked_email} /> }
        }
        Route::Settings => html! { <pages::SettingsPage /> },
        Route::Users => {
            html! { <pages::UsersPage current_admin_id={admin_id} current_realm_id={realm_id} /> }
        }
        Route::Groups => {
            html! { <pages::GroupsPage current_admin_id={admin_id} current_realm_id={realm_id}  /> }
        }
        Route::Permissions => {
            html! { <pages::PermissionsPage current_admin_id={admin_id} current_realm_id={realm_id} /> }
        }
        Route::Register { token } => html! { <pages::RegisterPage token={token} /> },
        Route::NotFound => html! { <pages::NotFoundPage /> },
    }
}
