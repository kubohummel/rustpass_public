use crate::utils::api::public_api_post_with_credentials;
use crate::router::Route;
use serde::{Deserialize, Serialize};
use web_sys::{HtmlInputElement, UrlSearchParams};
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Properties, PartialEq)]
pub struct OidcLoginProps {
    pub code: String,
    pub realm_id: String,
}

#[derive(Serialize)]
struct OidcLoginRequest {
    email: String,
    password: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OidcLoginResponseType {
    MfaRequired {
        mfa_session_token: String,
        masked_email: String,
    },
    Success {
        redirect_to: String,
    },
}

#[component]
pub fn OidcLoginPage(props: &OidcLoginProps) -> Html {
    let email_ref = use_node_ref();
    let password_ref = use_node_ref();
    let error_message = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let code = props.code.clone();
    let realm_id = props.realm_id.clone();

    let on_submit = {
        let email_ref = email_ref.clone();
        let password_ref = password_ref.clone();
        let error_message = error_message.clone();
        let loading = loading.clone();
        let code = code.clone();
        let realm_id = realm_id.clone();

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
            let code = code.clone();
            let realm_id = realm_id.clone();

            loading.set(true);
            error_message.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let request_body = OidcLoginRequest { email, password };

                let url = format!("/realm/{}/protocol/login?code={}", realm_id, code);

                let response = public_api_post_with_credentials(&url, &request_body).await;

                loading.set(false);

                match response {
                    Ok(resp) if resp.ok() => {
                        // Parse JSON response - could be MFA requirement or direct success
                        match resp.json::<OidcLoginResponseType>().await {
                            Ok(OidcLoginResponseType::MfaRequired {
                                mfa_session_token,
                                masked_email,
                            }) => {
                                // Redirect to OIDC MFA verification page
                                let encoded_email = urlencoding::encode(&masked_email).to_string();
                                if let Some(window) = web_sys::window() {
                                    let mfa_url = format!(
                                        "/oidc-mfa-verify/{}/{}/{}",
                                        realm_id, mfa_session_token, encoded_email
                                    );
                                    let _ = window.location().set_href(&mfa_url);
                                }
                            }
                            Ok(OidcLoginResponseType::Success { redirect_to }) => {
                                // Redirect to the client application
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().set_href(&redirect_to);
                                }
                            }
                            Err(_) => {
                                error_message.set(Some(
                                    "Failed to parse authentication response".to_string(),
                                ));
                            }
                        }
                    }
                    Ok(resp) if resp.status() == 401 || resp.status() == 403 => {
                        error_message.set(Some("Invalid email or password".to_string()));
                    }
                    Ok(resp) if resp.status() == 404 => {
                        error_message.set(Some("Invalid authentication session".to_string()));
                    }
                    Ok(resp) => {
                        error_message.set(Some(format!(
                            "Authentication failed with status {}",
                            resp.status()
                        )));
                    }
                    Err(_) => {
                        error_message
                            .set(Some("Network error. Is the backend running?".to_string()));
                    }
                }
            });
        })
    };

    // Extract client info from URL if available
    let client_info = use_state(|| {
        web_sys::window()
            .and_then(|w| w.location().search().ok())
            .and_then(|search| {
                if !search.is_empty() {
                    UrlSearchParams::new_with_str(&search)
                        .ok()
                        .and_then(|params| params.get("client_name"))
                } else {
                    None
                }
            })
    });

    html! {
        <div class="min-h-screen bg-gray-950 flex items-center justify-center p-4 animate-in fade-in duration-500">
            <div class="w-full max-w-md">
                <div class="bg-gray-900/50 border border-gray-800 rounded-2xl p-8 backdrop-blur-sm shadow-2xl">
                    <div class="mb-8">
                        <h1 class="text-3xl font-bold tracking-tight mb-2">{"Sign In"}</h1>
                        {
                            if let Some(client) = (*client_info).as_ref() {
                                html! {
                                    <p class="text-gray-500 text-sm">
                                        {"Sign in to continue to "}
                                        <span class="text-blue-400 font-semibold">{client}</span>
                                    </p>
                                }
                            } else {
                                html! {
                                    <p class="text-gray-500 text-sm">{"Enter your credentials to continue"}</p>
                                }
                            }
                        }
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
                                placeholder="user@example.com"
                                disabled={*loading}
                                autocomplete="email"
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
                                autocomplete="current-password"
                            />
                        </div>

                        if let Some(error) = (*error_message).as_ref() {
                            <div class="bg-red-500/10 border border-red-500/30 text-red-400 px-4 py-3 rounded-xl text-sm">
                                { error }
                            </div>
                        }

                        <div class="pt-2">
                            <button
                                type="submit"
                                class="w-full bg-blue-600 hover:bg-blue-500 text-white px-5 py-3 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed"
                                disabled={*loading}
                            >
                                { if *loading { "Logging in..." } else { "Log In" } }
                            </button>
                        </div>
                    </form>

                    <div class="mt-6 pt-6 border-t border-gray-800">
                        <p class="text-xs text-gray-600 text-center mb-3">
                            {"Forgot your password? "}
                            <a 
                                href="/forgot-password"
                                class="text-blue-500 hover:text-blue-400"
                            >
                                {"Reset it here"}
                            </a>
                        </p>
                        <p class="text-center text-sm text-gray-500">
                            {"This is an OAuth 2.0 / OpenID Connect authentication request"}
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
