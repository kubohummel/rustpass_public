use yew::prelude::*;
use yew_router::prelude::Link;

use crate::router::Route;

#[component]
pub fn NotFoundPage() -> Html {
    html! {
        <main class="page page--center">
            <section class="card">
                <h2>{ "404" }</h2>
                <p class="muted">{ "This page doesn't exist. Like your test coverage." }</p>
                <div class="actions">
                    <Link<Route> to={Route::Start} classes="btn btn--primary">{ "Back to start" }</Link<Route>>
                </div>
            </section>
        </main>
    }
}
