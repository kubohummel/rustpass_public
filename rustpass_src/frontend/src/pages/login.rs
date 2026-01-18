use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::router::Route;

#[derive(Serialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LoginResponse {
    MfaRequired {
        masked_email: String,
        user_id: i64,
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
    let username_ref = use_node_ref();
    let password_ref = use_node_ref();
    let error_message = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let navigator = use_navigator().unwrap();

    let on_submit = {
        let username_ref = username_ref.clone();
        let password_ref = password_ref.clone();
        let error_message = error_message.clone();
        let loading = loading.clone();
        let navigator = navigator.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let username = username_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            let password = password_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            if username.is_empty() || password.is_empty() {
                error_message.set(Some("Username and password are required".to_string()));
                return;
            }

            let error_message = error_message.clone();
            let loading = loading.clone();
            let navigator = navigator.clone();

            loading.set(true);
            error_message.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let request_body = LoginRequest { username, password };

                let response = Request::post("http://127.0.0.1:8888/auth/login")
                    .json(&request_body)
                    .unwrap()
                    .send()
                    .await;

                loading.set(false);

                match response {
                    Ok(resp) => {
                        if resp.ok() || resp.status() == 202 {
                            match resp.json::<LoginResponse>().await {
                                Ok(LoginResponse::MfaRequired {
                                    masked_email,
                                    user_id,
                                }) => {
                                    web_sys::console::log_1(
                                        &format!(
                                            "MFA required for user {} email {}",
                                            user_id, masked_email
                                        )
                                        .into(),
                                    );
                                    let encoded_email =
                                        urlencoding::encode(&masked_email).to_string();
                                    let route = Route::MfaVerify {
                                        user_id,
                                        masked_email: encoded_email.clone(),
                                    };
                                    navigator.push(&route);
                                }
                                Ok(LoginResponse::Success {
                                    token,
                                    refresh_token,
                                    ..
                                }) => {
                                    web_sys::console::log_1(&"Login success".into());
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
                            error_message.set(Some("Invalid username or password".to_string()));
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
                            <label for="username" class="block text-sm font-medium text-gray-400 mb-2">
                                {"Username"}
                            </label>
                            <input
                                ref={username_ref}
                                type="text"
                                id="username"
                                class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all"
                                placeholder="admin"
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
                            {"Test credentials: admin / admin"}
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
