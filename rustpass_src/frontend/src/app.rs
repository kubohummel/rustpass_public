use crate::components::realm_management::RealmManagementModal;
use crate::models::realm::Realm;
use crate::router;
use crate::router::Route;
use crate::utils::api::api_get;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use uuid::Uuid;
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
    let admin_id = use_state(|| Uuid::nil());
    let initial_realm_id = use_state(Uuid::nil);
    let is_superuser = use_state(|| true); // TODO
    let realms = use_state(Vec::new);
    let current_realm = use_state(|| None::<Realm>);
    let is_modal_open = use_state(|| false);
    let is_realm_modal_open = use_state(|| false);

    let is_auth = use_state(is_authenticated);
    let refresh_trigger = use_state(|| 0);

    let navigator = use_navigator().unwrap();
    let current_route = use_route::<Route>().unwrap_or(Route::Start);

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

    use_effect_with(is_auth.clone(), {
        let admin_id = admin_id.clone();
        let initial_realm_id = initial_realm_id.clone();
        let is_superuser = is_superuser.clone();

        move |is_auth| {
            if **is_auth {
                if let Some(token) = web_sys::window()
                    .and_then(|w| w.local_storage().ok().flatten())
                    .and_then(|s| s.get_item("auth_token").ok().flatten())
                {
                    if let Some(claims) = get_claims_from_token(&token) {
                        admin_id.set(claims.sub);
                        initial_realm_id.set(claims.realm_id);
                        is_superuser.set(claims.role == UserRole::SuperUser);
                    }
                }
            }
            || ()
        }
    });

    use_effect_with((*is_auth, *refresh_trigger), {
        let realms = realms.clone();
        let current_realm = current_realm.clone();
        let is_superuser = is_superuser.clone();
        let r_id = *initial_realm_id;
        move |(is_auth, _)| {
            if *is_auth {
                wasm_bindgen_futures::spawn_local(async move {
                    let url = if *is_superuser {
                        "http://127.0.0.1:8888/realm".to_string()
                    } else {
                        format!("http://127.0.0.1:8888/realm/{}", r_id)
                    };

                    if let Ok(response) = api_get(&url).await {
                        if *is_superuser {
                            if let Ok(data) = response.json::<Vec<Realm>>().await {
                                realms.set(data.clone());
                                if let Some(current) = &*current_realm {
                                    if let Some(updated) = data.iter().find(|r| r.id == current.id)
                                    {
                                        current_realm.set(Some(updated.clone()));
                                    } else {
                                        current_realm.set(data.first().cloned());
                                    }
                                } else {
                                    current_realm.set(data.first().cloned());
                                }
                            }
                        } else if let Ok(single_realm) = response.json::<Realm>().await {
                            let data = vec![single_realm.clone()];
                            realms.set(data);
                            current_realm.set(Some(single_realm));
                        }
                    }
                });
            }
            || ()
        }
    });
    let open_modal = {
        let is_modal_open = is_modal_open.clone();
        Callback::from(move |_| is_modal_open.set(true))
    };

    let select_realm = {
        let is_modal_open = is_modal_open.clone();
        let current_realm = current_realm.clone();
        Callback::from(move |r: Realm| {
            current_realm.set(Some(r));
            is_modal_open.set(false);
        })
    };

    let a_id = *admin_id;
    let r_id = current_realm
        .as_ref()
        .map(|r| r.id)
        .unwrap_or(*initial_realm_id);

    // If not authenticated, show login without sidebar
    if !*is_auth {
        return html! {
            <Switch<Route> render={move |route| router::switch(route, a_id, r_id)} />
        };
    }

    // Show full app with sidebar when authenticated
    html! {
        <div class="flex h-screen bg-gray-950 text-gray-100 font-sans">
        if *is_modal_open {
                <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm">
                    <div class="w-full max-w-md p-6 bg-gray-900 border border-gray-800 rounded-xl shadow-2xl">
                        <div class="flex justify-between items-center mb-6">
                            <h2 class="text-xl font-bold">{"Select Realm"}</h2>
                            <button onclick={let is_modal_open = is_modal_open.clone(); move |_| is_modal_open.set(false)} class="text-gray-500 hover:text-white">{"✕"}</button>
                        </div>
                        <div class="space-y-2">
                            {for realms.iter().map(|realm| {
                                let r = realm.clone();
                                let on_click = select_realm.reform(move |_| r.clone());
                                html! {
                                    <button onclick={on_click} class="w-full p-4 text-left bg-gray-800/50 hover:bg-blue-600/20 border border-gray-700 hover:border-blue-500 rounded-lg transition-all group">
                                        <div class="flex justify-between items-start">
                                            <div>
                                                <div class="font-bold text-gray-200 group-hover:text-white">{&realm.name}</div>
                                                <div class="text-sm text-gray-400 italic group-hover:text-gray-300">
                                                    {&realm.description}
                                                </div>
                                            </div>
                                            <div class="text-[10px] text-gray-600 font-mono bg-black/30 px-1.5 py-0.5 rounded">
                                                {"ID: "}{realm.id}
                                            </div>
                                        </div>
                                    </button>
                                }
                            })}
                        </div>
                    </div>
                </div>
            }

        if *is_realm_modal_open {
            <RealmManagementModal
                realms={(*realms).clone()}
                on_close={
                    let s = is_realm_modal_open.clone();
                    Callback::from(move |_| s.set(false))
                }
                on_refresh={
                    let rt = refresh_trigger.clone();
                    Callback::from(move |_| rt.set(*rt + 1))
                }
            />
        }

            <aside class="w-64 bg-gray-900 border border-gray-800 m-4 rounded-3xl flex flex-col shadow-2xl overflow-hidden">
                <div class="p-6 border-b border-gray-800/50">
                    <div class="flex items-center justify-between group">
                        <div>
                            <p class="text-[10px] font-black text-blue-500 uppercase tracking-[0.2em]">{"Current Realm"}</p>
                            <h1 class="text-xl font-bold truncate text-white">
                                { if let Some(r) = &*current_realm { &r.name } else { "Loading..." } }
                            </h1>
                            if let Some(r) = &*current_realm {
                                <p class="text-[11px] text-gray-500 italic truncate max-w-[150px]">
                                    { &r.description }
                                </p>
                            }
                        </div>

                        if *is_superuser {
                            <div class="flex gap-1">
                                <button onclick={open_modal} class="p-2 rounded-xl hover:bg-gray-800 text-gray-500 hover:text-white transition-all active:scale-90">
                                    <span class="text-sm">{"⇄"}</span>
                                </button>

                                <button
                                    onclick={let s = is_realm_modal_open.clone(); move |_| s.set(true)}
                                    class="p-2 rounded-xl hover:bg-gray-800 text-gray-500 hover:text-blue-400 transition-all active:scale-90"
                                >
                                    <span class="text-sm">{"⚙"}</span>
                                </button>
                            </div>
                        }
                    </div>
                </div>

                <nav class="flex-1 px-3 py-6 space-y-1">
                    <SidebarItem route={Route::Start} label="Dashboard" />
                    <SidebarItem route={Route::Users} label="Users" />
                    <SidebarItem route={Route::Groups} label="Groups" />
                    <SidebarItem route={Route::Permissions} label="Permissions" />

                    <div class="border-t border-gray-800/50">
                        <SidebarItem route={Route::Settings} label="Settings" />
                    </div>
                </nav>

                <div class="p-6 bg-gray-950/40">
                     <h2 class="text-lg font-black tracking-tighter text-gray-700">{"RUSTPASS"}</h2>
                </div>
            </aside>

            <main class="flex-1 overflow-y-auto bg-black">
                <div class="p-8 max-w-7xl mx-auto">
                    {
                        if r_id != Uuid::nil() {
                            html! { <Switch<Route> render={move |route| router::switch(route, a_id, r_id)} /> }
                        } else {
                            html! { <div class="text-gray-500">{"Loading identity..."}</div> }
                        }
                    }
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

// TODO: delete

#[derive(Deserialize)]
struct JwtPayload {
    sub: Uuid,
    realm_id: Uuid,
    role: UserRole,
}

fn get_claims_from_token(token: &str) -> Option<JwtPayload> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }

    if let Ok(decoded_vec) = URL_SAFE_NO_PAD.decode(parts[1]) {
        if let Ok(json_str) = std::str::from_utf8(&decoded_vec) {
            web_sys::console::log_1(&format!("JWT Payload: {}", json_str).into());
        }

        return serde_json::from_slice(&decoded_vec).ok();
    }
    None
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    SuperUser = -1,
    Admin = 1,
    User = 2,
}
