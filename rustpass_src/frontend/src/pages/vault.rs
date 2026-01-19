use yew::prelude::*;
use yew_router::prelude::Link;

use crate::router::Route;

#[component]
pub fn VaultPage() -> Html {
    html! {
        <main class="page page--center">
            <section class="card">
                <h2>{ "Vault" }</h2>
                <p class="muted">{ "Coming soon. Obviously." }</p>
                <div class="actions">
                    <Link<Route> to={Route::Start} classes="btn btn--secondary">{ "Back" }</Link<Route>>
                </div>
            </section>
        </main>
    }
}
