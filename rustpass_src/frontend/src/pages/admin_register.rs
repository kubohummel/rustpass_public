use crate::router::Route;
use crate::utils::api::{public_api_get, public_api_post};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AdminRegisterProps {
    pub token: String,
}

#[derive(Deserialize)]
struct AdminInviteDetails {
    email: String,
    first_name: String,
    last_name: String,
    role: String,
}

#[derive(Serialize)]
struct AdminRegisterRequest {
    token: Uuid,
    password: String,
    password_confirm: String,
}

#[component]
pub fn AdminRegisterPage(props: &AdminRegisterProps) -> Html {
    let navigator = use_navigator().unwrap();
    let loading = use_state(|| true);
    let invite_details = use_state(|| None::<AdminInviteDetails>);
    let password = use_state(String::new);
    let password_confirm = use_state(String::new);
    let error_message = use_state(|| None::<String>);
    let submitting = use_state(|| false);

    // Fetch invite details on mount
    {
        let token = props.token.clone();
        let invite_details = invite_details.clone();
        let loading = loading.clone();
        let error_message = error_message.clone();
        use_effect_with((), move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                let response = public_api_get(&format!("/auth/admin/invite/{}", token)).await;

                loading.set(false);

                match response {
                    Ok(resp) if resp.ok() => match resp.json::<AdminInviteDetails>().await {
                        Ok(details) => invite_details.set(Some(details)),
                        Err(_) => {
                            error_message.set(Some("Failed to parse invite details".to_string()))
                        }
                    },
                    _ => error_message.set(Some("Invalid or expired invitation link".to_string())),
                }
            });
            || ()
        });
    }

    let on_submit = {
        let token = props.token.clone();
        let password = password.clone();
        let password_confirm = password_confirm.clone();
        let error_message = error_message.clone();
        let submitting = submitting.clone();
        let navigator = navigator.clone();
        let invite_details = invite_details.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            if *submitting {
                return;
            }

            let _details = match (*invite_details).as_ref() {
                Some(d) => d,
                None => return,
            };

            let pwd = (*password).clone();
            let pwd_confirm = (*password_confirm).clone();

            if pwd.is_empty() || pwd_confirm.is_empty() {
                error_message.set(Some("Please fill in all fields".to_string()));
                return;
            }

            if pwd != pwd_confirm {
                error_message.set(Some("Passwords do not match".to_string()));
                return;
            }

            if pwd.len() < 8 {
                error_message.set(Some("Password must be at least 8 characters".to_string()));
                return;
            }

            let navigator = navigator.clone();
            let error_message = error_message.clone();
            let submitting = submitting.clone();

            let token_uuid = match Uuid::parse_str(&token) {
                Ok(uuid) => uuid,
                Err(_) => {
                    error_message.set(Some("Invalid token format".to_string()));
                    return;
                }
            };

            let request_body = AdminRegisterRequest {
                token: token_uuid,
                password: pwd.clone(),
                password_confirm: pwd_confirm.clone(),
            };

            submitting.set(true);

            wasm_bindgen_futures::spawn_local(async move {
                let response = public_api_post("/auth/admin/register", &request_body).await;

                submitting.set(false);

                match response {
                    Ok(resp) if resp.ok() => {
                        navigator.push(&Route::Login);
                    }
                    _ => {
                        error_message
                            .set(Some("Registration failed. Please try again.".to_string()));
                    }
                }
            });
        })
    };

    html! {
        <div class="min-h-screen bg-gradient-to-br from-gray-900 via-purple-900 to-gray-900 flex items-center justify-center p-4">
            <div class="w-full max-w-md">
                <div class="bg-gray-800/50 backdrop-blur-sm border border-gray-700 rounded-2xl shadow-2xl p-8">
                    <div class="text-center mb-8">
                        <div class="inline-flex items-center justify-center w-16 h-16 bg-purple-600/20 rounded-2xl mb-4">
                            <span class="text-3xl">{"👑"}</span>
                        </div>
                        <h1 class="text-3xl font-bold text-white tracking-tight">{"Admin Registration"}</h1>
                        <p class="text-gray-400 mt-2 text-sm">{"Set your password to activate your admin account"}</p>
                    </div>

                    if *loading {
                        <div class="text-center py-12">
                            <div class="inline-block animate-spin rounded-full h-12 w-12 border-4 border-gray-600 border-t-purple-500"></div>
                            <p class="text-gray-400 mt-4">{"Loading invitation details..."}</p>
                        </div>
                    } else if let Some(details) = (*invite_details).as_ref() {
                        <form onsubmit={on_submit} class="space-y-6">
                            // Display readonly admin info
                            <div class="space-y-4 bg-gray-900/30 p-4 rounded-xl border border-purple-700/30">
                                <div>
                                    <label class="block text-xs font-bold text-purple-500 uppercase tracking-wider mb-1">{"Email"}</label>
                                    <div class="text-gray-300 font-mono text-sm">{&details.email}</div>
                                </div>
                                <div class="grid grid-cols-2 gap-4">
                                    <div>
                                        <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-1">{"First Name"}</label>
                                        <div class="text-gray-300">{&details.first_name}</div>
                                    </div>
                                    <div>
                                        <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-1">{"Last Name"}</label>
                                        <div class="text-gray-300">{&details.last_name}</div>
                                    </div>
                                </div>
                                <div>
                                    <label class="block text-xs font-bold text-purple-500 uppercase tracking-wider mb-1">{"Role"}</label>
                                    <div class="text-purple-400 font-bold uppercase text-sm">{&details.role}</div>
                                </div>
                            </div>

                            // Password fields
                            <div>
                                <label for="password" class="block text-sm font-bold text-gray-300 mb-2">
                                    {"Password"}
                                </label>
                                <input
                                    type="password"
                                    id="password"
                                    class="w-full px-4 py-3 bg-gray-900/50 border border-gray-700 rounded-xl text-white focus:outline-none focus:border-purple-500 focus:ring-2 focus:ring-purple-500/20 transition-all"
                                    placeholder="Enter your password"
                                    oninput={let password = password.clone(); move |e: InputEvent| {
                                        let input: web_sys::HtmlInputElement = e.target_unchecked_into();
                                        password.set(input.value());
                                    }}
                                    required=true
                                />
                            </div>

                            <div>
                                <label for="password_confirm" class="block text-sm font-bold text-gray-300 mb-2">
                                    {"Confirm Password"}
                                </label>
                                <input
                                    type="password"
                                    id="password_confirm"
                                    class="w-full px-4 py-3 bg-gray-900/50 border border-gray-700 rounded-xl text-white focus:outline-none focus:border-purple-500 focus:ring-2 focus:ring-purple-500/20 transition-all"
                                    placeholder="Confirm your password"
                                    oninput={let password_confirm = password_confirm.clone(); move |e: InputEvent| {
                                        let input: web_sys::HtmlInputElement = e.target_unchecked_into();
                                        password_confirm.set(input.value());
                                    }}
                                    required=true
                                />
                            </div>

                            if let Some(error) = (*error_message).as_ref() {
                                <div class="bg-red-900/20 border border-red-500/30 rounded-xl p-4">
                                    <p class="text-red-400 text-sm text-center">{error}</p>
                                </div>
                            }

                            <button
                                type="submit"
                                disabled={*submitting}
                                class="w-full bg-purple-600 hover:bg-purple-500 text-white font-bold py-4 rounded-xl shadow-lg shadow-purple-900/40 transition-all active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed"
                            >
                                {if *submitting { "Completing Registration..." } else { "Complete Registration" }}
                            </button>
                        </form>
                    } else if let Some(error) = (*error_message).as_ref() {
                        <div class="text-center py-8">
                            <div class="bg-red-900/20 border border-red-500/30 rounded-xl p-6 mb-6">
                                <p class="text-red-400 text-lg font-semibold mb-2">{"Invalid Invitation"}</p>
                                <p class="text-gray-400 text-sm">{error}</p>
                            </div>
                            <button
                                onclick={let navigator = navigator.clone(); move |_| navigator.push(&Route::Login)}
                                class="text-purple-400 hover:text-purple-300 underline transition-colors"
                            >
                                {"Return to Login"}
                            </button>
                        </div>
                    }
                </div>
            </div>
        </div>
    }
}
