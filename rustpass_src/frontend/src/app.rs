use crate::router;
use crate::router::Route;
use yew::prelude::*;
use yew_router::prelude::*;

fn is_authenticated() -> bool {
    if let Some(window) = web_sys::window()
        && let Ok(Some(storage)) = window.local_storage()
        && let Ok(Some(_token)) = storage.get_item("auth_token")
    {
        return true;
    }
    false
}

#[component]
pub fn App() -> Html {
    html! {
        <BrowserRouter>
            <AppContent />
        </BrowserRouter>
    }
}

#[component]
fn AppContent() -> Html {
    let is_superuser = use_state(|| true);
    let current_realm = use_state(|| "Production-Main".to_string());
    let navigator = use_navigator().unwrap();
    let current_route = use_route::<Route>().unwrap_or(Route::Start);
    let is_auth = use_state(is_authenticated);

    // Check authentication on mount and route changes
    use_effect_with(current_route.clone(), {
        let is_auth = is_auth.clone();
        let navigator = navigator.clone();
        move |route| {
            let authenticated = is_authenticated();
            is_auth.set(authenticated);

            // Allow access to Login, Register, and MFA verify pages without authentication
            let is_public_route = matches!(
                route,
                Route::Login | Route::Register { .. } | Route::MfaVerify { .. }
            );

            if !authenticated && !is_public_route {
                navigator.push(&Route::Login);
            }
            || ()
        }
    });

    let on_switch_realm = {
        let current_realm = current_realm.clone();
        Callback::from(move |_| {
            current_realm.set("Staging-Area".to_string());
        })
    };

    // If not authenticated, show login without sidebar
    if !*is_auth {
        return html! {
            <Switch<Route> render={router::switch} />
        };
    }

    // Show full app with sidebar when authenticated
    html! {
        <div class="flex h-screen bg-gray-950 text-gray-100 font-sans">
            <aside class="w-64 bg-gray-900 border-r border-gray-800 flex flex-col">
                <div class="p-6 border-b border-gray-800/50">
                    <div class="flex items-center justify-between group">
                        <div>
                            <p class="text-[10px] font-black text-blue-500 uppercase tracking-[0.2em]">{"Current Realm"}</p>
                            <h1 class="text-xl font-bold truncate"> {&*current_realm} </h1>
                        </div>

                        {
                            if *is_superuser {
                                html! {
                                    <button onclick={on_switch_realm} class="p-1.5 rounded-md hover:bg-gray-800 text-gray-500 hover:text-white transition-colors">
                                        <span class="text-xs">{"⇄"}</span>
                                    </button>
                                }
                            } else {
                                html! {}
                            }
                        }
                    </div>
                </div>

                <nav class="flex-1 px-4 py-6 space-y-2">
                    <SidebarItem route={Route::Start} label="Dashboard" />
                    <SidebarItem route={Route::Users} label="Users" />
                    <SidebarItem route={Route::Groups} label="Groups" />
                    <SidebarItem route={Route::Permissions} label="Permissions" />

                    <div class="pt-4 mt-4 border-t border-gray-800">
                        <SidebarItem route={Route::Settings} label="Settings" />
                    </div>
                </nav>

                <div class="p-6 border-t border-gray-800 bg-gray-950/30">
                     <h2 class="text-lg font-black tracking-tighter text-gray-700">{"RUSTPASS"}</h2>
                </div>
            </aside>

            <main class="flex-1 overflow-y-auto bg-black">
                <div class="p-8 max-w-7xl mx-auto">
                    <Switch<Route> render={router::switch} />
                </div>
            </main>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct SidebarItemProps {
    route: Route,
    label: String,
}

#[component]
fn SidebarItem(props: &SidebarItemProps) -> Html {
    let navigator = use_navigator().unwrap();
    let current_route = use_route::<Route>().unwrap_or(Route::Start);
    let is_active = current_route == props.route;

    let onclick = {
        let route = props.route.clone();
        Callback::from(move |_| navigator.push(&route))
    };

    let active_class = if is_active {
        "bg-blue-600/10 text-blue-400 border-l-2 border-blue-500"
    } else {
        "text-gray-400 hover:bg-gray-800 hover:text-gray-200 border-l-2 border-transparent"
    };

    html! {
        <button {onclick} class={format!("w-full flex items-center gap-3 px-4 py-3 text-sm font-medium transition-all {}", active_class)}>
            <span>{props.label.clone()}</span>
        </button>
    }
}
