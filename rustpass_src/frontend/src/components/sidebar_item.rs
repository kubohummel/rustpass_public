use crate::router::Route;
use yew::{Callback, Html, Properties, component, html};
use yew_router::hooks::{use_navigator, use_route};

#[derive(Properties, PartialEq)]
pub struct SidebarItemProps {
    pub route: Route,
    pub label: String,
}

#[component]
pub fn SidebarItem(props: &SidebarItemProps) -> Html {
    let navigator = use_navigator().unwrap();
    let current_route = use_route::<Route>().unwrap_or(Route::Start);
    let is_active = current_route == props.route;

    let onclick = {
        let route = props.route.clone();
        Callback::from(move |_| navigator.push(&route))
    };

    let active_class = if is_active {
        "bg-blue-600/10 text-blue-400 rounded-xl border-l-2 border-blue-500"
    } else {
        "text-gray-400 rounded-xl hover:bg-gray-800 hover:text-gray-200 border-l-2 border-transparent"
    };

    html! {
        <button {onclick} class={format!("w-full flex items-center gap-3 px-4 py-3 text-sm font-medium transition-all {}", active_class)}>
            <span>{props.label.clone()}</span>
        </button>
    }
}
