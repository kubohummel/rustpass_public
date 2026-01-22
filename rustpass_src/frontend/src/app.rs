use crate::components::realm_management::RealmManagementModal;
use crate::components::sidebar::Sidebar;
use crate::models::realm::Realm;
use crate::pages::users::UserRole;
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
    let token_data = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("auth_token").ok().flatten())
        .and_then(|t| get_claims_from_token(&t));

    let admin_id = use_state(|| token_data.as_ref().map(|t| t.sub).unwrap_or_else(Uuid::nil));
    let initial_realm_id = use_state(|| {
        token_data
            .as_ref()
            .map(|t| t.realm_id)
            .unwrap_or_else(Uuid::nil)
    });
    let is_superuser = use_state(|| {
        token_data
            .as_ref()
            .map(|t| t.role == UserRole::SystemAdmin)
            .unwrap_or(false)
    });

    let realms = use_state(Vec::new);
    let is_realm_modal_open = use_state(|| false);

    let is_auth = use_state(is_authenticated);
    let refresh_trigger = use_state(|| 0);

    let navigator = use_navigator().unwrap();
    let current_route = use_route::<Route>().unwrap_or(Route::Start);

    let url_realm_id = match &current_route {
        Route::Users { realm_id } => Some(*realm_id),
        Route::Groups { realm_id } => Some(*realm_id),
        Route::Permissions { realm_id } => Some(*realm_id),
        Route::Settings { realm_id, .. } => Some(*realm_id),
        _ => None,
    };

    let current_realm_obj =
        url_realm_id.and_then(|id| realms.iter().find(|r: &&Realm| r.id == id).cloned());

    let on_realm_select = {
        let navigator = navigator.clone();
        let is_open = is_realm_modal_open.clone();
        Callback::from(move |r: Realm| {
            is_open.set(false);
            navigator.push(&Route::Users { realm_id: r.id });
        })
    };

    let a_id = *admin_id;
    let active_realm_id = url_realm_id.unwrap_or(*initial_realm_id);

    // Check authentication on mount and route changes
    use_effect_with(current_route.clone(), {
        let is_auth = is_auth.clone();
        let navigator = navigator.clone();
        move |route| {
            let authenticated = is_authenticated();
            is_auth.set(authenticated);

            // Allow access to Login, Register, MFA verify, and ChangeCredentials pages without full app context
            let is_public_route = matches!(
                route,
                Route::Login
                    | Route::Register { .. }
                    | Route::MfaVerify { .. }
                    | Route::ChangeCredentials { .. }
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
            if **is_auth
                && let Some(token) = web_sys::window()
                    .and_then(|w| w.local_storage().ok().flatten())
                    .and_then(|s| s.get_item("auth_token").ok().flatten())
                && let Some(claims) = get_claims_from_token(&token)
            {
                admin_id.set(claims.sub);
                initial_realm_id.set(claims.realm_id);
                is_superuser.set(claims.role == UserRole::SystemAdmin);
            }
            || ()
        }
    });

    use_effect_with((*is_auth, *refresh_trigger), {
        let realms = realms.clone();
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
                            }
                        } else if let Ok(single_realm) = response.json::<Realm>().await {
                            realms.set(vec![single_realm]);
                        }
                    }
                });
            }
            || ()
        }
    });

    // If not authenticated, show login without sidebar
    if !*is_auth {
        return html! {
            <Switch<Route> render={move |route| router::switch(route, a_id, active_realm_id)} />
        };
    }

    // Show full app with sidebar when authenticated
    html! {
        <div class="flex h-screen bg-gray-950 text-gray-100 font-sans">
            if *is_realm_modal_open {
                <RealmManagementModal
                    realms={(*realms).clone()}
                    current_realm_id={url_realm_id}
                    on_close={
                        let s = is_realm_modal_open.clone();
                        Callback::from(move |_| s.set(false))
                    }
                    on_refresh={
                        let rt = refresh_trigger.clone();
                        Callback::from(move |_| rt.set(*rt + 1))
                    }
                    on_select={on_realm_select}
                />
            }

            <Sidebar
                current_realm={current_realm_obj.clone()}
                current_user_id={*admin_id}
                is_superuser={*is_superuser}
                on_open_settings={
                    let s = is_realm_modal_open.clone();
                    Callback::from(move |_| s.set(true))
                }
            />

            <main class="flex-1 overflow-y-auto bg-black">
                <div class="p-8 max-w-7xl mx-auto">
                    if *admin_id != Uuid::nil() {
                        <Switch<Route> render={move |route| router::switch(route, a_id, active_realm_id)} />
                    } else {
                        <div class="flex flex-col items-center justify-center p-12">
                            <div class="animate-spin h-8 w-8 border-4 border-blue-500 border-t-transparent rounded-full mb-4"></div>
                            <div class="text-gray-500">{"Authenticating session..."}</div>
                        </div>
                    }
                </div>
            </main>
        </div>
    }
}

// Helper types and function for decoding JWT claims from the auth token.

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
        if let Ok(_json_str) = std::str::from_utf8(&decoded_vec) {
            // Intentionally avoid logging JWT payload to prevent leaking sensitive data.
        }

        return serde_json::from_slice(&decoded_vec).ok();
    }
    None
}
