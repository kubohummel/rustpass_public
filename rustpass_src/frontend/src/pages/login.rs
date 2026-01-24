use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::router::Route;
use crate::utils::api::public_api_post;

#[derive(Serialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LoginResponse {
    MfaRequired {
        masked_email: String,
        mfa_session_token: String,
    },
    Success {
        token: String,
        refresh_token: String,
        #[allow(dead_code)]
        ttl: u64,
    },
}

#[component]
pub fn LoginPage() -> Html {
    let email_ref = use_node_ref();
    let password_ref = use_node_ref();
    let error_message = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let navigator = use_navigator().unwrap();

    let on_submit = {
        let email_ref = email_ref.clone();
        let password_ref = password_ref.clone();
        let error_message = error_message.clone();
        let loading = loading.clone();
        let navigator = navigator.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let email = email_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            let password = password_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            if email.is_empty() || password.is_empty() {
                error_message.set(Some("Email and password are required".to_string()));
                return;
            }

            let error_message = error_message.clone();
            let loading = loading.clone();
            let navigator = navigator.clone();

            loading.set(true);
            error_message.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let request_body = LoginRequest { email, password };

                let response = public_api_post("/auth/login", &request_body).await;

                loading.set(false);

                match response {
                    Ok(resp) => {
                        if resp.ok() || resp.status() == 202 {
                            match resp.json::<LoginResponse>().await {
                                Ok(LoginResponse::MfaRequired {
                                    masked_email,
                                    mfa_session_token,
                                }) => {
                                    let encoded_email =
                                        urlencoding::encode(&masked_email).to_string();
                                    let route = Route::MfaVerify {
                                        mfa_session_token,
                                        masked_email: encoded_email.clone(),
                                    };
                                    navigator.push(&route);
                                }
                                Ok(LoginResponse::Success {
                                    token,
                                    refresh_token,
                                    ..
                                }) => {
                                    // Store token in local storage
                                    if let Some(window) = web_sys::window()
                                        && let Ok(Some(storage)) = window.local_storage()
                                    {
                                        let _ = storage.set_item("auth_token", &token);
                                        let _ = storage.set_item("refresh_token", &refresh_token);
                                    }
                                    navigator.push(&Route::Start);
                                }
                                Err(_) => {
                                    error_message.set(Some("Failed to parse response".to_string()));
                                }
                            }
                        } else {
                            error_message.set(Some("Invalid email or password".to_string()));
                        }
                    }
                    Err(_) => {
                        error_message
                            .set(Some("Network error. Is the backend running?".to_string()));
                    }
                }
            });
        })
    };

    html! {
        <div class="min-h-screen bg-gray-950 flex items-center justify-center p-4 animate-in fade-in duration-500">
            <div class="w-full max-w-md">
                <div class="bg-gray-900/50 border border-gray-800 rounded-2xl p-8 backdrop-blur-sm shadow-2xl">
                    <div class="mb-8">
                        <h1 class="text-3xl font-bold tracking-tight mb-2">{"Authentication Required"}</h1>
                        <p class="text-gray-500 text-sm">{"Enter credentials to access the system"}</p>
                    </div>

                    <form onsubmit={on_submit} class="space-y-5">
                        <div>
                            <label for="email" class="block text-sm font-medium text-gray-400 mb-2">
                                {"Email"}
                            </label>
                            <input
                                ref={email_ref}
                                type="email"
                                id="email"
                                class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all"
                                placeholder="admin@example.com"
                                disabled={*loading}
                            />
                        </div>

                        <div>
                            <label for="password" class="block text-sm font-medium text-gray-400 mb-2">
                                {"Password"}
                            </label>
                            <input
                                ref={password_ref}
                                type="password"
                                id="password"
                                class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all"
                                placeholder="••••••••"
                                disabled={*loading}
                            />
                        </div>

                        if let Some(error) = (*error_message).as_ref() {
                            <div class="bg-red-500/10 border border-red-500/30 text-red-400 px-4 py-3 rounded-xl text-sm">
                                { error }
                            </div>
                        }

                        <div class="flex gap-3 pt-2">
                            <button
                                type="submit"
                                class="flex-1 bg-blue-600 hover:bg-blue-500 text-white px-5 py-3 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed"
                                disabled={*loading}
                            >
                                { if *loading { "Authenticating..." } else { "Login" } }
                            </button>

                            <Link<Route>
                                to={Route::Start}
                                classes="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 px-5 py-3 rounded-xl font-bold transition-all active:scale-95 text-center"
                            >
                                {"Cancel"}
                            </Link<Route>>
                        </div>
                    </form>

                    <div class="mt-6 pt-6 border-t border-gray-800">
                        <p class="text-xs text-gray-600 text-center">
                            {"Forgot your password? "}
                            <Link<Route> to={Route::ForgotPassword} classes="text-blue-500 hover:text-blue-400">
                                {"Reset it here"}
                            </Link<Route>>
                        </p>
                        <p class="text-xs text-gray-600 text-center mt-2">
                            {"Admin login - use your email address"}
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
