use crate::utils::api::api_post;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Serialize, Deserialize, Clone)]
struct CreatePermissionDto {
    name: String,
    description: String,
}

#[derive(Properties, PartialEq)]
pub struct PermissionCreateFormV2Props {
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<MouseEvent>,
}

#[component]
pub fn PermissionCreateFormV2(props: &PermissionCreateFormV2Props) -> Html {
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

            if name.len() < 3 {
                error.set(Some(
                    "Permission name must be at least 3 characters".to_string(),
                ));
                return;
            }

            let error = error.clone();
            let loading = loading.clone();
            let on_success = on_success.clone();

            loading.set(true);
            error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let dto = CreatePermissionDto { name, description };

                let path = format!("/realm/{}/permission/client/{}", realm_id, client_id);

                let response = api_post(&path, &dto).await;

                loading.set(false);

                match response {
                    Ok(resp) if resp.ok() => {
                        on_success.emit(());
                    }
                    Ok(_) => {
                        error.set(Some("Failed to create permission".to_string()));
                    }
                    Err(_) => {
                        error.set(Some("Network error".to_string()));
                    }
                }
            });
        })
    };

    html! {
        <form onsubmit={on_submit} class="space-y-5">
            <div>
                <label for="name" class="block text-sm font-medium text-gray-400 mb-2">
                    {"Permission Name"}
                </label>
                <input
                    ref={name_ref}
                    type="text"
                    id="name"
                    class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-purple-500/50 focus:border-purple-500 transition-all font-mono"
                    placeholder="e.g. users.manage"
                    disabled={*loading}
                />
            </div>

            <div>
                <label for="description" class="block text-sm font-medium text-gray-400 mb-2">
                    {"Description"}
                </label>
                <input
                    ref={desc_ref}
                    type="text"
                    id="description"
                    class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-purple-500/50 focus:border-purple-500 transition-all"
                    placeholder="Permission description..."
                    disabled={*loading}
                />
            </div>

            if let Some(err) = (*error).as_ref() {
                <div class="bg-red-500/10 border border-red-500/30 text-red-400 px-4 py-3 rounded-xl text-sm">
                    {err}
                </div>
            }

            <div class="flex gap-3 pt-2">
                <button
                    type="submit"
                    class="flex-1 bg-purple-600 hover:bg-purple-500 text-white px-5 py-3 rounded-xl font-bold transition-all shadow-lg shadow-purple-900/20 active:scale-95 disabled:opacity-50"
                    disabled={*loading}
                >
                    {if *loading { "Creating..." } else { "Create Permission" }}
                </button>
                <button
                    type="button"
                    onclick={props.on_cancel.clone()}
                    class="flex-1 bg-gray-800 hover:bg-gray-700 text-white px-5 py-3 rounded-xl font-bold transition-all active:scale-95"
                    disabled={*loading}
                >
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
