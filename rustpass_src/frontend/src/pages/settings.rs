use uuid::Uuid;
use yew::prelude::*;

use crate::components::forms::credentials_form::CredentialsForm;
use crate::models::admin::Admin;
use crate::utils::api::{api_get, get_claims_from_token};

#[component]
pub fn SettingsPage() -> Html {
    let current_user = use_state(|| None::<Admin>);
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
                    && let Some(claims) = get_claims_from_token(&token)
                {
                    current_realm_id.set(claims.realm_id);

                    let path = format!("/realm/{}/admin/{}", claims.realm_id, claims.sub);
                    match api_get(&path).await {
                        Ok(response) if response.ok() => {
                            if let Ok(user) = response.json::<Admin>().await {
                                current_user.set(Some(user));
                            }
                        }
                        _ => {}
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
