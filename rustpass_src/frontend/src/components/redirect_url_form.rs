use crate::utils::api::api_post;
use serde::Serialize;
use uuid::Uuid;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Serialize)]
struct CreateRedirectUrlRequest {
    url: String,
}

#[derive(Properties, PartialEq)]
pub struct RedirectUrlFormProps {
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<MouseEvent>,
}

#[component]
pub fn RedirectUrlForm(props: &RedirectUrlFormProps) -> Html {
    let url_ref = use_node_ref();
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);

    let on_submit = {
        let url_ref = url_ref.clone();
        let error = error.clone();
        let loading = loading.clone();
        let on_success = props.on_success.clone();
        let realm_id = props.realm_id;
        let client_id = props.client_id;

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let url = url_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            if url.len() < 3 {
                error.set(Some("URL is too short".to_string()));
                return;
            }

            if !url.starts_with("http://") && !url.starts_with("https://") {
                error.set(Some("URL must start with http:// or https://".to_string()));
                return;
            }

            let error = error.clone();
            let loading = loading.clone();
            let on_success = on_success.clone();

            loading.set(true);
            error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let dto = CreateRedirectUrlRequest { url };

                let path = format!(
                    "/realm/{}/client/{}/redirect_url/create",
                    realm_id, client_id
                );

                let response = api_post(&path, &dto).await;

                loading.set(false);

                match response {
                    Ok(resp) if resp.ok() => {
                        on_success.emit(());
                    }
                    Ok(_) => {
                        error.set(Some("Failed to add redirect URL".to_string()));
                    }
                    Err(_) => {
                        error.set(Some("Security subsystem unreachable".to_string()));
                    }
                }
            });
        })
    };

    html! {
        <form onsubmit={on_submit} class="space-y-6">
            <div class="space-y-2">
                <label for="url" class="text-[10px] font-black text-gray-500 uppercase tracking-widest">
                    {"Redirect URL"}
                </label>
                <input
                    ref={url_ref}
                    type="text"
                    id="url"
                    class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-blue-500/50 transition-all placeholder:text-gray-700 font-mono text-sm"
                    placeholder="https://example.com/auth/callback"
                    disabled={*loading}
                />
                <p class="text-xs text-gray-600 italic">
                    {"Authorized redirect URI for OAuth2/OIDC flows. Users will be redirected here after authentication."}
                </p>
            </div>

            if let Some(err) = (*error).as_ref() {
                <div class="bg-red-500/10 border border-red-500/30 text-red-400 px-4 py-3 rounded-xl text-sm font-bold animate-in zoom-in-95">
                    {err}
                </div>
            }

            <div class="flex gap-3 pt-4">
                <button
                    type="submit"
                    class="flex-1 bg-blue-600 hover:bg-blue-500 text-white py-3 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95 disabled:opacity-50"
                    disabled={*loading}
                >
                    { if *loading { "Adding..." } else { "Add Redirect URL" } }
                </button>

                <button
                    type="button"
                    onclick={props.on_cancel.clone()}
                    class="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 py-3 rounded-xl font-bold transition-all active:scale-95"
                >
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
