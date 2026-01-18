use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages;

#[derive(Clone, Routable, PartialEq, Eq, Debug)]
pub enum Route {
    #[at("/")]
    Start,

    #[at("/login")]
    Login,

    #[at("/mfa-verify/:user_id/:masked_email")]
    MfaVerify { user_id: i64, masked_email: String },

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

pub fn switch(route: Route) -> Html {
    match route {
        Route::Start => html! { <pages::StartPage /> },
        Route::Login => html! { <pages::LoginPage /> },
        Route::MfaVerify {
            user_id,
            masked_email,
        } => html! { <pages::MfaVerifyPage user_id={user_id} masked_email={masked_email} /> },
        Route::Settings => html! { <pages::SettingsPage /> },
        Route::Users => html! { <pages::UsersPage current_admin_id={-1} /> },
        Route::Groups => html! { <pages::GroupsPage /> },
        Route::Permissions => html! { <pages::PermissionsPage /> },
        Route::Register { token } => html! { <pages::RegisterPage token={token} /> },
        Route::NotFound => html! { <pages::NotFoundPage /> },
    }
}
