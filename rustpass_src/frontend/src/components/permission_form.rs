use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Serialize, Deserialize, Clone)]
struct CreatePermissionDto {
    realm_id: Uuid,
    created_by: Uuid,
    name: String,
    description: String,
}

#[derive(Properties, PartialEq)]
pub struct PermissionFormProps {
    pub realm_id: Uuid,
    pub admin_id: Uuid,
    pub permission_id: Option<Uuid>,
    pub initial_name: Option<String>,
    pub initial_description: Option<String>,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<MouseEvent>,
}

#[component]
pub fn PermissionForm(props: &PermissionFormProps) -> Html {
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
        let admin_id = props.admin_id;
        let permission_id = props.permission_id;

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
                let dto = CreatePermissionDto {
                    realm_id,
                    created_by: admin_id,
                    name,
                    description,
                };

                let token = web_sys::window()
                    .and_then(|w| w.local_storage().ok().flatten())
                    .and_then(|s| s.get_item("auth_token").ok().flatten())
                    .unwrap_or_default();

                let url = if let Some(id) = permission_id {
                    format!("http://127.0.0.1:8888/realm/{}/permission/{}", realm_id, id)
                } else {
                    format!("http://127.0.0.1:8888/realm/{}/permission/create", realm_id)
                };

                let request = if permission_id.is_some() {
                    Request::put(&url)
                } else {
                    Request::post(&url)
                };

                let response = request
                    .header("Authorization", &format!("Bearer {}", token))
                    .json(&dto)
                    .unwrap()
                    .send()
                    .await;

                loading.set(false);

                match response {
                    Ok(resp) if resp.ok() => {
                        on_success.emit(());
                    }
                    Ok(_) => {
                        error.set(Some("Failed to save permission".to_string()));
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
                    value={props.initial_name.clone().unwrap_or_default()}
                    class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all font-mono"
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
                    value={props.initial_description.clone().unwrap_or_default()}
                    class="w-full px-4 py-3 bg-gray-950 border border-gray-800 rounded-xl text-white placeholder-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500 transition-all"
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
                    class="flex-1 bg-blue-600 hover:bg-blue-500 text-white px-5 py-3 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95 disabled:opacity-50"
                    disabled={*loading}
                >
                    { if *loading { "Saving..." } else if props.permission_id.is_some() { "Update" } else { "Create" } }
                </button>

                <button
                    type="button"
                    onclick={props.on_cancel.clone()}
                    class="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 px-5 py-3 rounded-xl font-bold transition-all active:scale-95"
                >
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
