use serde::Deserialize;
use web_sys::UrlSearchParams;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::router::Route;

#[derive(Properties, PartialEq, Clone)]
pub struct OidcAuthProps {
    pub realm_id: String,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum OidcAuthResponse {
    Redirect {
        redirect_to: String,
    },
    LoginRequired {
        login_url: String,
    },
    ErrorRedirect {
        redirect_to: String,
        error: String,
        state: Option<String>,
    },
}

#[component]
pub fn OidcAuthPage(props: &OidcAuthProps) -> Html {
    let realm_id = props.realm_id.clone();
    let error_message = use_state(|| None::<String>);
    let processing = use_state(|| true);
    let location = use_location().expect("Location should be available");

    // web_sys::console::log_1(&format!("OidcAuthPage mounted with realm_id: {}", realm_id).into());
    // web_sys::console::log_1(&format!("Full location query: {:?}", location.query_str()).into());

    // Effect to handle the auth request on mount
    {
        let realm_id = realm_id.clone();
        let error_message = error_message.clone();
        let processing = processing.clone();
        let query_str = location.query_str().to_string();

        use_effect_with((), move |_| {
            web_sys::console::log_1(&"Effect running".into());
            wasm_bindgen_futures::spawn_local(async move {
                web_sys::console::log_1(&"Async block started".into());

                // Use the query string from location
                let query_string = if query_str.is_empty() {
                    String::new()
                } else {
                    format!("{}", query_str)
                };

                web_sys::console::log_1(&format!("Query string: {}", query_string).into());

                if query_string.is_empty() || query_string == "?" {
                    error_message.set(Some(
                        "Missing required query parameters (client_id, etc.)".to_string(),
                    ));
                    processing.set(false);
                    return;
                }

                // Build the backend URL - use localhost to match cookie domain
                let backend_url = format!(
                    "http://localhost:8888/realm/{}/protocol/openid-connect/auth{}",
                    realm_id, query_string
                );

                web_sys::console::log_1(&format!("Calling backend: {}", backend_url).into());

                // Call the backend with credentials to send cookies
                let response = gloo_net::http::Request::get(&backend_url)
                    .credentials(web_sys::RequestCredentials::Include)
                    .send()
                    .await;

                web_sys::console::log_1(&format!("Got response: {:?}", response).into());

                match response {
                    Ok(resp) if resp.ok() => {
                        let resp_text = resp.text().await.unwrap_or_default();
                        web_sys::console::log_1(&format!("Backend response: {}", resp_text).into());

                        match serde_json::from_str::<OidcAuthResponse>(&resp_text) {
                            Ok(OidcAuthResponse::Redirect { redirect_to }) => {
                                web_sys::console::log_1(
                                    &format!("Redirecting to client: {}", redirect_to).into(),
                                );
                                // Session exists, redirect to client
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().set_href(&redirect_to);
                                }
                            }
                            Ok(OidcAuthResponse::LoginRequired { login_url }) => {
                                web_sys::console::log_1(
                                    &format!("Login required, redirecting to: {}", login_url)
                                        .into(),
                                );
                                // No session, redirect to login page (frontend URL)
                                if let Some(window) = web_sys::window() {
                                    // The login_url is a relative path, get current frontend origin
                                    let frontend_origin = window
                                        .location()
                                        .origin()
                                        .unwrap_or_else(|_| "http://localhost:8080".to_string());
                                    let full_login_url =
                                        format!("{}{}", frontend_origin, login_url);
                                    web_sys::console::log_1(
                                        &format!("Full login URL: {}", full_login_url).into(),
                                    );
                                    let _ = window.location().set_href(&full_login_url);
                                }
                            }
                            Ok(OidcAuthResponse::ErrorRedirect {
                                redirect_to, error, ..
                            }) => {
                                // Error occurred, redirect back to client with error
                                web_sys::console::error_1(
                                    &format!("OAuth error: {}", error).into(),
                                );
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().set_href(&redirect_to);
                                }
                            }
                            Err(e) => {
                                error_message.set(Some(format!("Failed to parse response: {}", e)));
                                processing.set(false);
                            }
                        }
                    }
                    Ok(resp) => {
                        let status = resp.status();
                        let text = resp
                            .text()
                            .await
                            .unwrap_or_else(|_| "Unknown error".to_string());
                        error_message.set(Some(format!(
                            "Authentication request failed ({}): {}",
                            status, text
                        )));
                        processing.set(false);
                    }
                    Err(e) => {
                        error_message.set(Some(format!("Network error: {}", e)));
                        processing.set(false);
                    }
                }
            });

            || ()
        });
    }

    html! {
        <div class="min-h-screen bg-gray-950 flex items-center justify-center p-4">
            <div class="w-full max-w-md">
                <div class="bg-gray-900/50 border border-gray-800 rounded-2xl p-8 backdrop-blur-sm shadow-2xl text-center">
                    {
                        if *processing {
                            html! {
                                <>
                                    <div class="flex justify-center mb-4">
                                        <div class="animate-spin h-12 w-12 border-4 border-blue-500 border-t-transparent rounded-full"></div>
                                    </div>
                                    <h2 class="text-xl font-semibold mb-2">{"Processing Authentication"}</h2>
                                    <p class="text-gray-500 text-sm">{"Validating your request..."}</p>
                                </>
                            }
                        } else if let Some(error) = (*error_message).as_ref() {
                            html! {
                                <>
                                    <div class="mb-4">
                                        <svg class="w-16 h-16 mx-auto text-red-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path>
                                        </svg>
                                    </div>
                                    <h2 class="text-xl font-semibold mb-2 text-red-400">{"Authentication Error"}</h2>
                                    <p class="text-gray-400 text-sm mb-4">{ error }</p>
                                    <p class="text-gray-600 text-xs">{"Please contact the application administrator or try again."}</p>
                                </>
                            }
                        } else {
                            html! {
                                <>
                                    <h2 class="text-xl font-semibold mb-2">{"Redirecting..."}</h2>
                                    <p class="text-gray-500 text-sm">{"Please wait..."}</p>
                                </>
                            }
                        }
                    }
                </div>
            </div>
        </div>
    }
}
