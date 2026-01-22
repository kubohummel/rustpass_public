use uuid::Uuid;
use yew::prelude::*;

use crate::pages::credentials_form::{CredentialsForm, CurrentUser};

#[derive(Properties, PartialEq)]
pub struct ChangeCredentialsProps {
    pub realm_id: Uuid,
    pub user_id: Uuid,
}

#[component]
pub fn ChangeCredentialsPage(props: &ChangeCredentialsProps) -> Html {
    let current_user = use_state(|| None::<CurrentUser>);
    let loading = use_state(|| true);
    let realm_id = props.realm_id;
    let user_id = props.user_id;

    // Fetch current user data on mount
    {
        let current_user = current_user.clone();
        let loading = loading.clone();

        use_effect_with((realm_id, user_id), move |&(r_id, u_id)| {
            let current_user = current_user.clone();
            let loading = loading.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("http://127.0.0.1:8888/realm/{}/user/{}", r_id, u_id);
                match crate::utils::api::api_get(&url).await {
                    Ok(response) if response.ok() => {
                        if let Ok(user) = response.json::<CurrentUser>().await {
                            current_user.set(Some(user));
                        }
                    }
                    _ => {}
                }
                loading.set(false);
            });
            || ()
        });
    }

    html! {
        <div class="min-h-screen bg-gray-950 flex items-center justify-center p-4 animate-in fade-in duration-500">
            <div class="w-full max-w-md">
                <div class="bg-gray-900/50 border border-gray-800 rounded-2xl p-8 backdrop-blur-sm shadow-2xl">
                    <div class="mb-8">
                        <h1 class="text-3xl font-bold tracking-tight mb-2">{"Change Credentials"}</h1>
                        <p class="text-gray-500 text-sm">{"Update your profile information and password"}</p>
                    </div>

                    <CredentialsForm
                        user={(*current_user).clone()}
                        loading={*loading}
                        realm_id={realm_id}
                        show_skip_button=true
                        on_submit={Callback::noop()}
                    />
                </div>
            </div>
        </div>
    }
}
