use crate::components::sidebar::Sidebar;
use crate::models::admin::AdminRole;
use crate::models::realm::Realm;
use crate::pages::realm::realm_management_modal::RealmManagementModal;
use crate::router;
use crate::router::Route;
use crate::utils::api::{api_get, get_claims_from_token, get_token};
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
    let navigator = use_navigator().unwrap();
    let current_route = use_route::<Route>().unwrap_or(Route::Start);

    let is_auth = use_state(is_authenticated);
    let admin_id = use_state(Uuid::nil);
    let current_realm_id = use_state(Uuid::nil);
    let is_superuser = use_state(|| false);
    let realms = use_state(Vec::<Realm>::new);

    let is_realm_modal_open = use_state(|| false);
    let refresh_trigger = use_state(|| 0);

    let on_realm_select = {
        let navigator = navigator.clone();
        let is_open = is_realm_modal_open.clone();
        Callback::from(move |r: Realm| {
            is_open.set(false);
            navigator.push(&Route::Clients { realm_id: r.id });
        })
    };

    // Check authentication on mount and route changes
    use_effect_with(current_route.clone(), {
        let is_auth = is_auth.clone();
        let navigator = navigator.clone();
        move |route| {
            let authenticated = is_authenticated();
            is_auth.set(authenticated);

            // Allow access to Login, Register, MFA verify, and OIDC login pages without full app context
            let is_public_route = matches!(
                route,
                Route::Login
                    | Route::Register { .. }
                    | Route::RegisterSuccess
                    | Route::AdminRegister { .. }
                    | Route::MfaVerify { .. }
                    | Route::OidcAuth { .. }
                    | Route::OidcLogin { .. }
                    | Route::OidcMfaVerify { .. }
                    | Route::ForgotPassword
                    | Route::ResetPassword { .. }
            );

            if !authenticated && !is_public_route {
                navigator.push(&Route::Login);
            }
            || ()
        }
    });

    use_effect_with((current_route.clone(), is_auth.clone()), {
        let admin_id = admin_id.clone();
        let current_realm_id = current_realm_id.clone();
        let is_superuser = is_superuser.clone();
        let is_auth_state = is_auth.clone();
        let navigator = navigator.clone();

        move |(route, _)| {
            let authenticated = is_authenticated();
            is_auth_state.set(authenticated);

            if authenticated {
                if let Some(claims) = get_claims_from_token(&get_token()) {
                    admin_id.set(claims.sub);
                    current_realm_id.set(claims.realm_id);
                    is_superuser.set(claims.role == AdminRole::SystemAdmin);
                }
            } else {
                let is_public = matches!(
                    route,
                    Route::Login
                        | Route::Register { .. }
                        | Route::RegisterSuccess
                        | Route::AdminRegister { .. }
                        | Route::MfaVerify { .. }
                        | Route::OidcAuth { .. }
                        | Route::OidcLogin { .. }
                        | Route::OidcMfaVerify { .. }
                        | Route::ForgotPassword
                        | Route::ResetPassword { .. }
                );
                if !is_public {
                    navigator.push(&Route::Login);
                }
            }
            || ()
        }
    });

    use_effect_with(
        (*is_auth, *admin_id, *current_realm_id, *refresh_trigger),
        {
            let realms = realms.clone();
            let is_superuser = is_superuser.clone();
            let navigator = navigator.clone();

            move |(auth, a_id, r_id, _)| {
                let auth = *auth;
                let a_id = *a_id;
                let r_id = *r_id;

                if auth && a_id != Uuid::nil() {
                    let realms = realms.clone();
                    let is_superuser = *is_superuser;
                    let navigator = navigator.clone();

                    wasm_bindgen_futures::spawn_local(async move {
                        let path = if is_superuser {
                            "/realm".to_string()
                        } else {
                            if r_id == Uuid::nil() {
                                return;
                            }
                            format!("/realm/{}", r_id)
                        };

                        match api_get(&path).await {
                            Ok(response) => {
                                let status = response.status();

                                if status == 200 {
                                    // Try to parse as single realm first (for non-superusers)
                                    if !is_superuser {
                                        match response.json::<Realm>().await {
                                            Ok(single) => {
                                                realms.set(vec![single.clone()]);
                                                navigator.push(&Route::Clients {
                                                    realm_id: single.id,
                                                });
                                            }
                                            Err(_) => {}
                                        }
                                    } else {
                                        match response.json::<Vec<Realm>>().await {
                                            Ok(data) => {
                                                if !data.is_empty() && r_id == Uuid::nil() {
                                                    navigator.push(&Route::Clients {
                                                        realm_id: data[0].id,
                                                    });
                                                }
                                                realms.set(data);
                                            }
                                            Err(_) => {}
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    });
                }
                || ()
            }
        },
    );

    let url_realm_id = match &current_route {
        Route::Clients { realm_id }
        | Route::Users { realm_id }
        | Route::Admins { realm_id }
        | Route::Permissions { realm_id }
        | Route::Settings { realm_id, .. } => Some(*realm_id),
        _ => None,
    };

    let effective_realm_id = url_realm_id.unwrap_or(*current_realm_id);
    let current_realm_obj = if effective_realm_id != Uuid::nil() {
        realms.iter().find(|r| r.id == effective_realm_id).cloned()
    } else {
        None
    };

    let active_realm_id = url_realm_id.unwrap_or(*current_realm_id);
    let is_public_route = matches!(
        current_route,
        Route::Login
            | Route::RegisterSuccess
            | Route::Register { .. }
            | Route::AdminRegister { .. }
            | Route::MfaVerify { .. }
            | Route::OidcAuth { .. }
            | Route::OidcLogin { .. }
            | Route::OidcMfaVerify { .. }
            | Route::ForgotPassword
            | Route::ResetPassword { .. }
    );

    if is_public_route {
        html! {
            <div class="h-screen bg-gray-950 text-gray-100 font-sans">
                <Switch<Route> render={move |route| router::switch(route, *admin_id, active_realm_id)} />
            </div>
        }
    } else {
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
                            <Switch<Route> render={move |route| router::switch(route, *admin_id, active_realm_id)} />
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
}
