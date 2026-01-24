use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::router::Route;
use crate::utils::api::public_api_post;

#[derive(Serialize)]
struct RequestPasswordResetRequest {
    email: String,
}

#[derive(Deserialize)]
struct RequestPasswordResetResponse {
    message: String,
}

#[component]
pub fn ForgotPasswordPage() -> Html {
    let email_ref = use_node_ref();
    let error_message = use_state(|| None::<String>);
    let success_message = use_state(|| None::<String>);
    let loading = use_state(|| false);

    let on_submit = {
        let email_ref = email_ref.clone();
        let error_message = error_message.clone();
        let success_message = success_message.clone();
        let loading = loading.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let email = email_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            if email.is_empty() {
                error_message.set(Some("Email is required".to_string()));
                return;
            }

            let error_message = error_message.clone();
            let success_message = success_message.clone();
            let loading = loading.clone();

            loading.set(true);
            error_message.set(None);
            success_message.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let request_body = RequestPasswordResetRequest { 
                    email,
                };

                let response = public_api_post("/auth/request-password-reset", &request_body).await;

                loading.set(false);

                match response {
                    Ok(resp) => {
                        if resp.ok() {
                            match resp.json::<RequestPasswordResetResponse>().await {
                                Ok(response) => {
                                    success_message.set(Some(response.message));
                                }
                                Err(_) => {
                                    error_message.set(Some("Failed to parse response".to_string()));
                                }
                            }
                        } else {
                            error_message.set(Some("Failed to send reset email".to_string()));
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
                        <h1 class="text-3xl font-bold tracking-tight mb-2">{"Forgot Password"}</h1>
                        <p class="text-gray-500 text-sm">{"Enter your email to receive a password reset link"}</p>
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

                        <div class="flex gap-3 pt-2">
                            <button
                                type="submit"
                                class="flex-1 bg-blue-600 hover:bg-blue-500 text-white px-5 py-3 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed"
                                disabled={*loading}
                            >
                                { if *loading { "Sending..." } else { "Send Reset Link" } }
                            </button>

                            <Link<Route>
                                to={Route::Login}
                                classes="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 px-5 py-3 rounded-xl font-bold transition-all active:scale-95 text-center"
                            >
                                {"Back to Login"}
                            </Link<Route>>
                        </div>
                    </form>

                    <div class="mt-6 pt-6 border-t border-gray-800">
                        <p class="text-xs text-gray-600 text-center">
                            {"Remember your password? "}
                            <Link<Route> to={Route::Login} classes="text-blue-500 hover:text-blue-400">
                                {"Login here"}
                            </Link<Route>>
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
