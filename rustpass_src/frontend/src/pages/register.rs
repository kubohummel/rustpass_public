use crate::router::Route;
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Properties, PartialEq)]
pub struct RegisterProps {
    pub token: String,
    pub realm_id: Uuid
}

#[derive(Deserialize)]
struct InviteDetails {
    email: String,
    first_name: String,
    last_name: String,
    username: String,
}

#[derive(Serialize)]
struct RegisterRequest {
    token: String,
    username: String,
    first_name: String,
    last_name: String,
    password: String,
    password_confirm: String,
}

#[component]
pub fn RegisterPage(props: &RegisterProps) -> Html {
    let navigator = use_navigator().unwrap();
    let loading = use_state(|| true);
    let invite_details = use_state(|| None::<InviteDetails>);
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
                let response =
                    Request::get(&format!("http://127.0.0.1:8888/user/invite/{}", token))
                        .send()
                        .await;

                loading.set(false);

                match response {
                    Ok(resp) if resp.ok() => match resp.json::<InviteDetails>().await {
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

    let realm_id = props.realm_id;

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

            let details = match (*invite_details).as_ref() {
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

            let token_clone = token.clone();
            let navigator = navigator.clone();
            let error_message = error_message.clone();
            let submitting = submitting.clone();

            let request_body = RegisterRequest {
                token: token_clone.clone(),
                username: details.username.clone(),
                first_name: details.first_name.clone(),
                last_name: details.last_name.clone(),
                password: pwd.clone(),
                password_confirm: pwd_confirm.clone(),
            };

            submitting.set(true);

            let r_id = realm_id;

            wasm_bindgen_futures::spawn_local(async move {
                let response = Request::post("http://127.0.0.1:8888/user/register")
                    .json(&request_body)
                    .unwrap()
                    .send()
                    .await;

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
        <div class="min-h-screen bg-gradient-to-br from-gray-900 via-blue-900 to-gray-900 flex items-center justify-center p-4">
            <div class="w-full max-w-md">
                <div class="bg-gray-800/50 backdrop-blur-sm border border-gray-700 rounded-2xl shadow-2xl p-8">
                    <div class="text-center mb-8">
                        <h1 class="text-3xl font-bold text-white tracking-tight">{"Complete Registration"}</h1>
                        <p class="text-gray-400 mt-2 text-sm">{"Set your password to activate your account"}</p>
                    </div>

                    if *loading {
                        <div class="text-center py-12">
                            <div class="inline-block animate-spin rounded-full h-12 w-12 border-4 border-gray-600 border-t-blue-500"></div>
                            <p class="text-gray-400 mt-4">{"Loading invitation details..."}</p>
                        </div>
                    } else if let Some(details) = (*invite_details).as_ref() {
                        <form onsubmit={on_submit} class="space-y-6">
                            // Display readonly user info
                            <div class="space-y-4 bg-gray-900/30 p-4 rounded-xl border border-gray-700">
                                <div>
                                    <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-1">{"Email"}</label>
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
                                    <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-1">{"Username"}</label>
                                    <div class="text-gray-300 font-mono text-sm">{&details.username}</div>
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
                                    class="w-full px-4 py-3 bg-gray-900/50 border border-gray-700 rounded-xl text-white focus:outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 transition-all"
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
                                    class="w-full px-4 py-3 bg-gray-900/50 border border-gray-700 rounded-xl text-white focus:outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 transition-all"
                                    placeholder="Confirm your password"
                                    oninput={let password_confirm = password_confirm.clone(); move |e: InputEvent| {
                                        let input: web_sys::HtmlInputElement = e.target_unchecked_into();
                                        password_confirm.set(input.value());
                                    }}
                                    required=true
                                />
                            </div>

                            if let Some(error) = (*error_message).as_ref() {
                                <div class="bg-red-900/20 border border-red-500/50 text-red-400 px-4 py-3 rounded-xl text-sm">
                                    {error}
                                </div>
                            }

                            <button
                                type="submit"
                                disabled={*submitting}
                                class="w-full bg-blue-600 hover:bg-blue-500 disabled:bg-gray-600 disabled:cursor-not-allowed text-white font-bold py-3 rounded-xl transition-all shadow-lg shadow-blue-900/40 active:scale-95"
                            >
                                if *submitting {
                                    {"Registering..."}
                                } else {
                                    {"Complete Registration"}
                                }
                            </button>
                        </form>
                    } else {
                        <div class="text-center py-12">
                            <div class="w-16 h-16 bg-red-900/20 border border-red-500/20 rounded-full flex items-center justify-center mx-auto mb-4">
                                <span class="text-red-500 text-2xl font-black">{"!"}</span>
                            </div>
                            <h3 class="text-xl font-bold text-white mb-2">{"Invalid Invitation"}</h3>
                            if let Some(error) = (*error_message).as_ref() {
                                <p class="text-gray-400 text-sm mb-6">{error}</p>
                            }
                            <button
                                onclick={let navigator = navigator.clone(); move |_| navigator.push(&Route::Login)}
                                class="text-blue-400 hover:text-blue-300 font-medium transition-colors"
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
