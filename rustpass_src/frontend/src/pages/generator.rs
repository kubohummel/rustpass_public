use yew::prelude::*;
use yew_router::prelude::Link;

use crate::router::Route;

#[component]
pub fn GeneratorPage() -> Html {
    html! {
        <main class="page page--center">
            <section class="card">
                <h2>{ "Password Generator" }</h2>
                <p class="muted">{ "Also coming soon. Shocking." }</p>
                <div class="actions">
                    <Link<Route> to={Route::Start} classes="btn btn--secondary">{ "Back" }</Link<Route>>
                </div>
            </section>
        </main>
    }
}
