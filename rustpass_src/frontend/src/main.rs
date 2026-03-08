mod app;
mod components;
mod models;
mod pages;
mod router;
mod services;
mod utils;

use app::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
