use yew::prelude::*;
use yew_router::prelude::*;

mod pages;
mod router;

use crate::router::Route;

#[component]
fn App() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Route> render={router::switch} />
        </BrowserRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}