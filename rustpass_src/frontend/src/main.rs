mod app;
mod components;
mod models;
mod pages;
mod router;
mod utils;

use app::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
