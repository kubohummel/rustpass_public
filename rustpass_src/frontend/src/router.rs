use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages;

#[derive(Clone, Routable, PartialEq, Eq, Debug)]
pub enum Route {
    #[at("/")]
    Start,

    #[at("/vault")]
    Vault,

    #[at("/generator")]
    Generator,

    #[at("/settings")]
    Settings,

    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(route: Route) -> Html {
    match route {
        Route::Start => html! { <pages::StartPage /> },
        Route::Vault => html! { <pages::VaultPage /> },
        Route::Generator => html! { <pages::GeneratorPage /> },
        Route::Settings => html! { <pages::SettingsPage /> },
        Route::NotFound => html! { <pages::NotFoundPage /> },
    }
}

