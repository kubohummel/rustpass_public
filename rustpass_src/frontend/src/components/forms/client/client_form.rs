use crate::models::client::CreateClientDto;
use crate::utils::api::{api_post, api_put};
use uuid::Uuid;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ClientFormProps {
    pub realm_id: Uuid,
    pub client_id: Option<Uuid>,
    pub initial_name: Option<String>,
    pub initial_description: Option<String>,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<MouseEvent>,
}

#[component]
pub fn ClientForm(props: &ClientFormProps) -> Html {
    let name_ref = use_node_ref();
    let desc_ref = use_node_ref();
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);

    let on_submit = {
        let name_ref = name_ref.clone();
        let desc_ref = desc_ref.clone();
        let error = error.clone();
        let loading = loading.clone();
        let on_success = props.on_success.clone();
        let realm_id = props.realm_id;
        let client_id = props.client_id;

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let name = name_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            let description = desc_ref
                .cast::<HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();

            if name.len() < 2 {
                error.set(Some("Client name is too short".to_string()));
                return;
            }

            let error = error.clone();
            let loading = loading.clone();
            let on_success = on_success.clone();

            loading.set(true);
            error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let dto = CreateClientDto {
                    realm_id,
                    name,
                    description,
                };

                let path = if let Some(id) = client_id {
                    format!("/realm/{}/client/{}", realm_id, id)
                } else {
                    format!("/realm/{}/client/create", realm_id)
                };

                let response = if client_id.is_some() {
                    api_put(&path, &dto).await
                } else {
                    api_post(&path, &dto).await
                };

                loading.set(false);

                match response {
                    Ok(resp) if resp.ok() => {
                        on_success.emit(());
                    }
                    Ok(_) => {
                        error.set(Some("Failed to save client application".to_string()));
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
            if let Some(id) = props.client_id {
                 <div class="space-y-2">
                    <label class="text-[10px] font-black text-blue-500 uppercase tracking-widest">{"Client Identity"}</label>
                    <div class="relative group">
                        <span class="absolute left-4 top-1/2 -translate-y-1/2 text-blue-500 font-bold">{"#"}</span>
                        <input type="text"
                            value={id.to_string()}
                            disabled=true
                            class="w-full bg-blue-900/5 border border-blue-500/10 rounded-xl py-3 pl-10 pr-4 text-blue-400/50 font-mono text-[13px] cursor-not-allowed"
                        />
                    </div>
                </div>
            }

            <div class="space-y-2">
                <label for="name" class="text-[10px] font-black text-gray-500 uppercase tracking-widest">
                    {"Application Name"}
                </label>
                <input
                    ref={name_ref}
                    type="text"
                    id="name"
                    value={props.initial_name.clone().unwrap_or_default()}
                    class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-blue-500/50 transition-all placeholder:text-gray-700"
                    placeholder="e.g. Mobile-App-Production"
                    disabled={*loading}
                />
            </div>

            <div class="space-y-2">
                <label for="description" class="text-[10px] font-black text-gray-500 uppercase tracking-widest">
                    {"Resource Description"}
                </label>
                <input
                    ref={desc_ref}
                    type="text"
                    id="description"
                    value={props.initial_description.clone().unwrap_or_default()}
                    class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-blue-500/50 transition-all placeholder:text-gray-700"
                    placeholder="Briefly describe this client's purpose..."
                    disabled={*loading}
                />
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
                    { if *loading { "Syncing..." } else if props.client_id.is_some() { "Update Client" } else { "Register Client" } }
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
