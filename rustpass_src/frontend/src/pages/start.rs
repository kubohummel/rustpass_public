use yew::prelude::*;
use yew_router::prelude::Link;

use crate::router::Route;

#[component]
pub fn StartPage() -> Html {
    html! {
        <main class="page page--center">
            <section class="card hero">
                <header class="hero__header">
                    <h1 class="hero__title">{ "RustPass" }</h1>
                    <p class="hero__subtitle">
                        { "A password manager UI that doesn't hate your eyes." }
                    </p>
                </header>

                <div class="grid">
                    <Link<Route> to={Route::Vault} classes="btn btn--primary">
                        { "Open Vault" }
                    </Link<Route>>

                    <Link<Route> to={Route::Generator} classes="btn btn--secondary">
                        { "Generate Password" }
                    </Link<Route>>

                    <Link<Route> to={Route::Settings} classes="btn btn--ghost">
                        { "Settings" }
                    </Link<Route>>

                    <a
                        class="btn btn--danger"
                        href="https://github.com/"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        { "Panic Button" }
                    </a>
                </div>

                <footer class="hero__footer">
                    <p class="muted">
                        { "Buttons go somewhere. Features will follow. Probably." }
                    </p>
                </footer>
            </section>
        </main>
    }
}
