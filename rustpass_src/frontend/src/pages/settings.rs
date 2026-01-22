use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use uuid::Uuid;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages::credentials_form::{CredentialsForm, CurrentUser};
use crate::router::Route;

#[derive(Deserialize)]
struct JwtPayload {
    sub: Uuid,
    realm_id: Uuid,
}

fn get_claims_from_token(token: &str) -> Option<JwtPayload> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }

    if let Ok(decoded_vec) = URL_SAFE_NO_PAD.decode(parts[1]) {
        return serde_json::from_slice(&decoded_vec).ok();
    }
    None
}

#[component]
pub fn SettingsPage() -> Html {
    let current_user = use_state(|| None::<CurrentUser>);
    let current_realm_id = use_state(Uuid::nil);
    let loading = use_state(|| true);

    // Fetch current user data from JWT on mount
    {
        let current_user = current_user.clone();
        let current_realm_id = current_realm_id.clone();
        let loading = loading.clone();

        use_effect_with((), move |_| {
            let current_user = current_user.clone();
            let current_realm_id = current_realm_id.clone();
            let loading = loading.clone();

            wasm_bindgen_futures::spawn_local(async move {
                if let Some(token) = web_sys::window()
                    .and_then(|w| w.local_storage().ok().flatten())
                    .and_then(|s| s.get_item("auth_token").ok().flatten())
                {
                    if let Some(claims) = get_claims_from_token(&token) {
                        current_realm_id.set(claims.realm_id);

                        let url = format!("http://127.0.0.1:8888/realm/{}/user/{}", claims.realm_id, claims.sub);
                        match crate::utils::api::api_get(&url).await {
                            Ok(response) if response.ok() => {
                                if let Ok(user) = response.json::<CurrentUser>().await {
                                    current_user.set(Some(user));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                loading.set(false);
            });
            || ()
        });
    }

    html! {
        <div class="space-y-6">
            <div class="flex items-center justify-between">
                <div>
                    <h1 class="text-3xl font-bold text-white">{"Settings"}</h1>
                    <p class="text-gray-400 mt-1">{"Manage your account settings"}</p>
                </div>
            </div>

            <div class="bg-gray-900/50 border border-gray-800 rounded-xl p-8 backdrop-blur-sm">
                <div class="mb-8">
                    <h2 class="text-2xl font-bold text-white mb-2">{"Change Credentials"}</h2>
                    <p class="text-gray-400 text-sm">{"Update your profile information and password"}</p>
                </div>

                <CredentialsForm
                    user={(*current_user).clone()}
                    loading={*loading}
                    realm_id={*current_realm_id}
                    show_skip_button=false
                    on_submit={Callback::noop()}
                />
            </div>
        </div>
    }
}
