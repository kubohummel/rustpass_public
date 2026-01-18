use crate::router::Route;
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MfaVerifyProps {
    pub user_id: i64,
    pub masked_email: String,
}

#[derive(Serialize)]
struct MfaVerifyRequest {
    user_id: i64,
    code: String,
}

#[derive(Deserialize)]
struct AuthResponse {
    token: String,
    refresh_token: String,
}

#[component]
pub fn MfaVerifyPage(props: &MfaVerifyProps) -> Html {
    let navigator = use_navigator().unwrap();
    let code = use_state(String::new);
    let error_message = use_state(|| None::<String>);
    let submitting = use_state(|| false);

    // Decode the masked email
    let decoded_email = urlencoding::decode(&props.masked_email)
        .unwrap_or_else(|_| props.masked_email.clone().into())
        .to_string();

    let on_submit = {
        let code = code.clone();
        let error_message = error_message.clone();
        let submitting = submitting.clone();
        let navigator = navigator.clone();
        let user_id = props.user_id;

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            if *submitting {
                return;
            }

            let code_value = (*code).clone();

            if code_value.is_empty() {
                error_message.set(Some("Please enter the verification code".to_string()));
                return;
            }

            submitting.set(true);
            error_message.set(None);

            let code = code.clone();
            let error_message = error_message.clone();
            let submitting = submitting.clone();
            let navigator = navigator.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let request_body = MfaVerifyRequest {
                    user_id,
                    code: code_value,
                };

                let response = Request::post("http://127.0.0.1:8888/auth/mfa/verify")
                    .json(&request_body)
                    .unwrap()
                    .send()
                    .await;

                submitting.set(false);

                match response {
                    Ok(resp) if resp.ok() => match resp.json::<AuthResponse>().await {
                        Ok(auth) => {
                            if let Some(storage) =
                                web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                            {
                                let _ = storage.set_item("auth_token", &auth.token);
                                let _ = storage.set_item("refresh_token", &auth.refresh_token);
                            }
                            navigator.push(&Route::Start);
                        }
                        Err(_) => {
                            error_message.set(Some("Failed to process response".to_string()));
                        }
                    },
                    Ok(resp) => {
                        let status = resp.status();
                        let message = match status {
                            400 | 422 => "Invalid or expired verification code".to_string(),
                            401 | 403 => {
                                "You are not authorized to verify this code".to_string()
                            }
                            500..=599 => {
                                "Server error while verifying code. Please try again later."
                                    .to_string()
                            }
                            _ => format!(
                                "Failed to verify code (server returned status {}).",
                                status
                            ),
                        };
                        error_message.set(Some(message));
                        code.set(String::new());
                    }
                    Err(_) => {
                        error_message.set(Some("Network error occurred".to_string()));
                    }
                }
            });
        })
    };

    let on_code_change = {
        let code = code.clone();
        Callback::from(move |e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            let value = input.value();
            // Only allow digits and limit to 6 characters
            if value.chars().all(|c| c.is_ascii_digit()) && value.len() <= 6 {
                code.set(value);
            }
        })
    };

    html! {
        <div class="min-h-screen flex items-center justify-center bg-gray-950 animate-in fade-in duration-500">
            <div class="bg-gray-900/50 border border-gray-800 rounded-2xl p-8 backdrop-blur-sm shadow-2xl w-96">
                <h2 class="text-2xl font-bold mb-6 text-center">{"Verify Your Identity"}</h2>

                <div class="mb-6 text-center">
                    <p class="text-gray-400 mb-2 text-sm">{"We've sent a verification code to:"}</p>
                    <p class="font-mono text-sm text-blue-400">{&decoded_email}</p>
                </div>

                <form onsubmit={on_submit}>
                    <div class="mb-6">
                        <label for="code" class="block text-sm font-medium text-gray-400 mb-2">
                            {"Verification Code"}
                        </label>
                        <input
                            type="text"
                            id="code"
                            value={(*code).clone()}
                            oninput={on_code_change}
                            class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all text-center text-2xl tracking-[0.5em] font-mono"
                            placeholder="000000"
                            maxlength="6"
                            autocomplete="off"
                            disabled={*submitting}
                        />
                        <p class="mt-2 text-xs text-gray-500">{"Enter the 6-digit code from your email"}</p>
                    </div>

                    if let Some(error) = (*error_message).as_ref() {
                        <div class="mb-4 p-3 bg-red-500/10 border border-red-500/30 text-red-400 rounded-xl text-sm">
                            {error}
                        </div>
                    }

                    <button
                        type="submit"
                        disabled={*submitting || (*code).len() != 6}
                        class="w-full bg-blue-500 text-white py-3 px-4 rounded-xl hover:bg-blue-600 disabled:bg-gray-700 disabled:cursor-not-allowed disabled:text-gray-500 transition-all font-medium"
                    >
                        {if *submitting { "Verifying..." } else { "Verify" }}
                    </button>
                </form>

                <div class="mt-6 text-center text-sm text-gray-500">
                    <p>{"Didn't receive the code?"}</p>
                    <button
                        class="text-blue-400 hover:text-blue-300 mt-1 transition-colors"
                        onclick={Callback::from(|_| {
                            // Implement resend functionality if needed
                        })}
                    >
                        {"Resend code"}
                    </button>
                </div>
            </div>
        </div>
    }
}
