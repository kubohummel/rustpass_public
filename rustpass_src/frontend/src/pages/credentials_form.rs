use crate::router::Route;
use crate::utils::api::api_put;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct CurrentUser {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub role_id: i64,
    pub username: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Serialize)]
struct UpdateCredentialsRequest {
    realm_id: Uuid,
    role_id: i64,
    username: String,
    email: String,
    password_hash: String,
    first_name: String,
    last_name: String,
    created_by: Option<Uuid>,
}

#[derive(Properties, PartialEq)]
pub struct CredentialsFormProps {
    pub user: Option<CurrentUser>,
    pub loading: bool,
    pub realm_id: Uuid,
    pub on_submit: Callback<()>,
    #[prop_or_default = true]
    pub show_skip_button: bool,
}

#[component]
pub fn CredentialsForm(props: &CredentialsFormProps) -> Html {
    let first_name_ref = use_node_ref();
    let last_name_ref = use_node_ref();
    let current_password_ref = use_node_ref();
    let new_password_ref = use_node_ref();
    let confirm_password_ref = use_node_ref();

    let error_message = use_state(|| None::<String>);
    let submitting = use_state(|| false);
    let success_message = use_state(|| false);
    let navigator = use_navigator().unwrap();

    let on_form_submit = {
        let first_name_ref = first_name_ref.clone();
        let last_name_ref = last_name_ref.clone();
        let current_password_ref = current_password_ref.clone();
        let new_password_ref = new_password_ref.clone();
        let confirm_password_ref = confirm_password_ref.clone();

        let user = props.user.clone();
        let realm_id = props.realm_id;
        let error_message = error_message.clone();
        let success_message = success_message.clone();
        let submitting = submitting.clone();
        let on_submit = props.on_submit.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if *submitting {
                return;
            }

            let current_user = match user.as_ref() {
                Some(u) => u.clone(),
                None => return,
            };

            let current_pwd = current_password_ref
                .cast::<HtmlInputElement>()
                .map(|i| i.value())
                .unwrap_or_default();
            let new_pwd = new_password_ref
                .cast::<HtmlInputElement>()
                .map(|i| i.value())
                .unwrap_or_default();
            let confirm_pwd = confirm_password_ref
                .cast::<HtmlInputElement>()
                .map(|i| i.value())
                .unwrap_or_default();
            let first_name = first_name_ref
                .cast::<HtmlInputElement>()
                .map(|i| i.value())
                .unwrap_or_default();
            let last_name = last_name_ref
                .cast::<HtmlInputElement>()
                .map(|i| i.value())
                .unwrap_or_default();

            let error_message = error_message.clone();
            let success_message = success_message.clone();
            let submitting = submitting.clone();
            let on_submit = on_submit.clone();
            let navigator = navigator.clone();
            let r_id = realm_id;

            if current_pwd.is_empty() || first_name.is_empty() || last_name.is_empty() {
                error_message.set(Some("Current password and names are required".to_string()));
                return;
            }

            let password_to_send = if !new_pwd.is_empty() {
                if new_pwd != confirm_pwd {
                    error_message.set(Some("New passwords do not match".to_string()));
                    return;
                }
                new_pwd
            } else {
                current_pwd
            };

            submitting.set(true);
            error_message.set(None);

            let on_submit = on_submit.clone();
            let user_id = current_user.id;

            wasm_bindgen_futures::spawn_local(async move {
                let request_body = UpdateCredentialsRequest {
                    realm_id: current_user.realm_id,
                    role_id: current_user.role_id,
                    username: current_user.username,
                    email: current_user.email,
                    password_hash: password_to_send,
                    first_name,
                    last_name,
                    created_by: None,
                };

                let url = format!("http://127.0.0.1:8888/realm/{}/user/{}", realm_id, user_id);

                match api_put(&url, &request_body).await {
                    Ok(response) if response.ok() => {
                        success_message.set(true);
                        on_submit.emit(());
                        let navigator = navigator.clone();
                        let r_id = realm_id;

                        gloo_timers::callback::Timeout::new(1000, move || {
                            navigator.push(&Route::Users { realm_id: r_id });
                        })
                        .forget();
                    }
                    Ok(res) => {
                        submitting.set(false);
                        error_message
                            .set(Some(format!("Update failed (Status: {})", res.status())));
                    }
                    Err(e) => {
                        submitting.set(false);
                        error_message.set(Some(e.to_string()));
                    }
                }
            });
        })
    };

    html! {
        <form onsubmit={on_form_submit} class="space-y-6">
            if let Some(user) = props.user.as_ref() {
                <>
                    // Immutable Info
                    <div class="grid grid-cols-2 gap-4 bg-gray-900/30 p-4 rounded-xl border border-gray-800">
                        <div>
                            <label class="block text-[10px] font-black text-gray-500 uppercase tracking-widest mb-1">{"Username"}</label>
                            <div class="text-gray-300 font-mono text-sm">{&user.username}</div>
                        </div>
                        <div>
                            <label class="block text-[10px] font-black text-gray-500 uppercase tracking-widest mb-1">{"Email"}</label>
                            <div class="text-gray-300 font-mono text-sm">{&user.email}</div>
                        </div>
                    </div>

                    // Names
                    <div class="grid grid-cols-2 gap-4">
                        <div class="space-y-2">
                            <label class="text-sm font-medium text-gray-400">{"First Name"}</label>
                            <input ref={first_name_ref} type="text" value={user.first_name.clone()} class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white focus:ring-2 focus:ring-blue-500/50 outline-none transition-all" />
                        </div>
                        <div class="space-y-2">
                            <label class="text-sm font-medium text-gray-400">{"Last Name"}</label>
                            <input ref={last_name_ref} type="text" value={user.last_name.clone()} class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white focus:ring-2 focus:ring-blue-500/50 outline-none transition-all" />
                        </div>
                    </div>

                    // Security Section
                    <div class="space-y-4 pt-4 border-t border-gray-800">
                        <div class="space-y-2">
                            <label class="text-sm font-medium text-red-400/80">{"Current Password (Required to save)"}</label>
                            <input ref={current_password_ref} type="password" placeholder="••••••••" required=true class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white focus:ring-2 focus:ring-red-500/30 outline-none transition-all" />
                        </div>

                        <div class="grid grid-cols-2 gap-4">
                            <div class="space-y-2">
                                <label class="text-sm font-medium text-gray-400">{"New Password (Optional)"}</label>
                                <input ref={new_password_ref} type="password" placeholder="Leave empty to keep" class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white focus:ring-2 focus:ring-blue-500/50 outline-none transition-all" />
                            </div>
                            <div class="space-y-2">
                                <label class="text-sm font-medium text-gray-400">{"Confirm New"}</label>
                                <input ref={confirm_password_ref} type="password" placeholder="Leave empty to keep" class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white focus:ring-2 focus:ring-blue-500/50 outline-none transition-all" />
                            </div>
                        </div>
                    </div>

                    if let Some(error) = (*error_message).as_ref() {
                        <div class="text-red-400 text-sm bg-red-500/10 p-3 rounded-lg border border-red-500/20">{error}</div>
                    }
                    if *success_message {
                        <div class="text-green-400 text-sm bg-green-500/10 p-3 rounded-lg border border-green-500/20">{"Identity updated successfully."}</div>
                    }

                    <div class="flex gap-3">
                        <button type="submit" disabled={*submitting} class="flex-1 bg-blue-600 hover:bg-blue-500 text-white font-bold py-3 rounded-xl transition-all active:scale-95">
                            {if *submitting { "Updating..." } else { "Update Identity" }}
                        </button>
                        // <button type="button" onclick={on_skip} class="px-6 bg-gray-800 text-gray-400 rounded-xl hover:bg-gray-700 transition-all">{"Cancel"}</button>
                    </div>
                </>
            }
        </form>
    }
}

#[derive(Properties, PartialEq)]
pub struct PasswordFieldsProps {
    pub show: bool,
    pub password_ref: NodeRef,
    pub password_confirm_ref: NodeRef,
    pub submitting: bool,
}

#[component]
fn PasswordFields(props: &PasswordFieldsProps) -> Html {
    if !props.show {
        return html! {};
    }

    html! {
        <>
            <div>
                <label for="password" class="block text-sm font-medium text-gray-400 mb-2">
                    {"New Password"}
                </label>
                <input
                    ref={props.password_ref.clone()}
                    type="password"
                    id="password"
                    class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all"
                    placeholder="••••••••"
                    disabled={props.submitting}
                    required=true
                />
                <p class="text-gray-600 text-xs mt-1">{"Minimum 8 characters"}</p>
            </div>

            <div>
                <label for="password_confirm" class="block text-sm font-medium text-gray-400 mb-2">
                    {"Confirm Password"}
                </label>
                <input
                    ref={props.password_confirm_ref.clone()}
                    type="password"
                    id="password_confirm"
                    class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all"
                    placeholder="••••••••"
                    disabled={props.submitting}
                    required=true
                />
            </div>
        </>
    }
}
