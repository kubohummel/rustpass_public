mod pages;
mod router;
mod components;
mod app;
mod models;

use app::App;


fn main() {
    yew::Renderer::<App>::new().render();
}