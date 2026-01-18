use yew::prelude::*;
use yew_router::prelude::Link;

use crate::router::Route;

#[component]
pub fn SettingsPage() -> Html {
    html! {
        <main class="page page--center">
            <section class="card">
                <h2>{ "Settings" }</h2>
                <p class="muted">{ "Yet another placeholder page." }</p>
                <div class="actions">
                    <Link<Route> to={Route::Start} classes="btn btn--secondary">{ "Back" }</Link<Route>>
                </div>
            </section>
        </main>
    }
}
