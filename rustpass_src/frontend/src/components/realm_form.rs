use crate::models::realm::Realm;
use crate::utils::api::{api_post, api_put};
use serde::Serialize;
use yew::prelude::*;

#[derive(Serialize)]
struct RealmPayload {
    name: String,
    description: String,
}

#[derive(Properties, PartialEq)]
pub struct RealmFormProps {
    pub realm: Option<Realm>,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<()>,
}

#[component]
pub fn RealmForm(props: &RealmFormProps) -> Html {
    let name = use_state(|| {
        props
            .realm
            .as_ref()
            .map(|r| r.name.clone())
            .unwrap_or_default()
    });
    let description = use_state(|| {
        props
            .realm
            .as_ref()
            .map(|r| r.description.clone())
            .unwrap_or_default()
    });
    let error = use_state(|| None::<String>);

    let on_submit = {
        let name = name.clone();
        let description = description.clone();
        let realm_id = props.realm.as_ref().map(|r| r.id);
        let on_success = props.on_success.clone();
        let error = error.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let payload = RealmPayload {
                name: (*name).clone(),
                description: (*description).clone(),
            };

            let on_success = on_success.clone();
            let error = error.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let path = if let Some(id) = realm_id {
                    format!("/realm/{}", id)
                } else {
                    "/realm/create".to_string()
                };
                
                let result = if let Some(id) = realm_id {
                    api_put(&path, &payload).await
                } else {
                    api_post(&path, &payload).await
                };

                if result.is_ok() {
                    on_success.emit(());
                } else {
                    error.set(Some("Failed to save realm.".to_string()));
                }
            });
        })
    };

    html! {
        <form onsubmit={on_submit} class="space-y-4 bg-gray-800/50 p-6 rounded-xl border border-gray-700">
            <h3 class="text-lg font-bold text-white">
                { if props.realm.is_some() { "Edit Realm" } else { "Create New Realm" } }
            </h3>

            if let Some(err) = &*error {
                <p class="text-red-400 text-xs">{err}</p>
            }

            <div>
                <label class="block text-xs font-black uppercase text-gray-500 mb-1">{"Name"}</label>
                <input
                    class="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-2 text-white focus:border-blue-500 outline-none"
                    value={(*name).clone()}
                    oninput={let n = name.clone(); Callback::from(move |e: InputEvent| n.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value()))}
                />
            </div>

            <div>
                <label class="block text-xs font-black uppercase text-gray-500 mb-1">{"Description"}</label>
                <textarea
                    class="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-2 text-white focus:border-blue-500 outline-none"
                    value={(*description).clone()}
                    oninput={let d = description.clone(); Callback::from(move |e: InputEvent| d.set(e.target_unchecked_into::<web_sys::HtmlTextAreaElement>().value()))}
                />
            </div>

            <div class="flex gap-3 pt-2">
                <button type="submit" class="flex-1 py-2 bg-blue-600 hover:bg-blue-500 text-white rounded-lg font-bold transition-colors">
                    {"Save Realm"}
                </button>
                <button type="button" onclick={let c = props.on_cancel.clone(); move |_| c.emit(())} class="px-4 py-2 text-gray-400 hover:text-white transition-colors">
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
