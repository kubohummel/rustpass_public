use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::utils::api::public_api_post;

#[derive(Serialize)]
struct ResetPasswordRequest {
    token: String,
    new_password: String,
}

#[derive(Deserialize)]
struct ResetPasswordResponse {
    message: String,
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub token: String,
}

#[component]
pub fn ResetPasswordPage(props: &Props) -> Html {
    let password_ref = use_node_ref();
    let confirm_password_ref = use_node_ref();
    let error_message = use_state(|| None::<String>);
    let success_message = use_state(|| None::<String>);
    let loading = use_state(|| false);

    // Decode the URL-encoded token
    let decoded_token = urlencoding::decode(&props.token)
        .unwrap_or_else(|_| std::borrow::Cow::Borrowed(&props.token))
        .to_string();

    let on_submit = {
        let password_ref = password_ref.clone();
        let confirm_password_ref = confirm_password_ref.clone();
        let error_message = error_message.clone();
        let success_message = success_message.clone();
        let loading = loading.clone();
        let token = decoded_token.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let password = password_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            let confirm_password = confirm_password_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            if password.is_empty() || confirm_password.is_empty() {
                error_message.set(Some("Both password fields are required".to_string()));
                return;
            }

            if password != confirm_password {
                error_message.set(Some("Passwords do not match".to_string()));
                return;
            }

            if password.len() < 8 {
                error_message.set(Some("Password must be at least 8 characters".to_string()));
                return;
            }

            let error_message = error_message.clone();
            let success_message = success_message.clone();
            let loading = loading.clone();
            let token = token.clone();

            loading.set(true);
            error_message.set(None);
            success_message.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let request_body = ResetPasswordRequest {
                    token,
                    new_password: password,
                };

                let response = public_api_post("/auth/reset-password", &request_body).await;

                loading.set(false);

                match response {
                    Ok(resp) => {
                        if resp.ok() {
                            match resp.json::<ResetPasswordResponse>().await {
                                Ok(response) => {
                                    success_message.set(Some(response.message));
                                }
                                Err(_) => {
                                    error_message.set(Some("Failed to parse response".to_string()));
                                }
                            }
                        } else if resp.status() == 400 {
                            error_message.set(Some(
                                "Invalid or expired reset token. Please request a new one."
                                    .to_string(),
                            ));
                        } else {
                            error_message.set(Some("Failed to reset password".to_string()));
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
                        <h1 class="text-3xl font-bold tracking-tight mb-2">{"Reset Password"}</h1>
                        <p class="text-gray-500 text-sm">{"Enter your new password"}</p>
                    </div>

                    <form onsubmit={on_submit} class="space-y-5">
                        <div>
                            <label for="password" class="block text-sm font-medium text-gray-400 mb-2">
                                {"New Password"}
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

                        <div>
                            <label for="confirm-password" class="block text-sm font-medium text-gray-400 mb-2">
                                {"Confirm Password"}
                            </label>
                            <input
                                ref={confirm_password_ref}
                                type="password"
                                id="confirm-password"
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

                        if let Some(success) = (*success_message).as_ref() {
                            <div class="bg-green-500/10 border border-green-500/30 text-green-400 px-4 py-3 rounded-xl text-sm">
                                { success }
                            </div>
                        }

                        <button
                            type="submit"
                            class="w-full bg-blue-600 hover:bg-blue-500 text-white px-5 py-3 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed"
                            disabled={*loading}
                        >
                            { if *loading { "Resetting..." } else { "Reset Password" } }
                        </button>
                    </form>

                    <div class="mt-6 pt-6 border-t border-gray-800">
                        <p class="text-xs text-gray-600 text-center">
                            {"Password must be at least 8 characters"}
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
