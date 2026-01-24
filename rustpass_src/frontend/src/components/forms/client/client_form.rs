use crate::pages::client::hooks::use_client_form_logic;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ClientFormProps {
    pub realm_id: Uuid,
    #[prop_or_default]
    pub client_id: Option<Uuid>,
    #[prop_or_default]
    pub initial_name: Option<String>,
    #[prop_or_default]
    pub initial_description: Option<String>,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<MouseEvent>,
}
#[component]
pub fn ClientForm(props: &ClientFormProps) -> Html {
    let state = use_client_form_logic(props.realm_id, props.client_id, props.on_success.clone());

    {
        let name = state.name.clone();
        let desc = state.description.clone();
        let initial_name = props.initial_name.clone();
        let initial_desc = props.initial_description.clone();
        use_effect_with((), move |_| {
            if let Some(n) = initial_name {
                name.set(n);
            }
            if let Some(d) = initial_desc {
                desc.set(d);
            }
            || ()
        });
    }

    html! {
        <form onsubmit={state.on_submit} class="space-y-6">
            if let Some(id) = props.client_id {
                 <div class="space-y-2 opacity-60">
                    <label class="text-[10px] font-black text-blue-500 uppercase tracking-widest">{"Client Identity"}</label>
                    <input type="text" value={id.to_string()} disabled=true
                        class="w-full bg-blue-900/5 border border-blue-500/10 rounded-xl py-3 px-4 text-blue-400/50 font-mono text-[13px]" />
                </div>
            }

            <div class="space-y-2">
                <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Application Name"}</label>
                <input
                    type="text" required=true
                    value={(*state.name).clone()}
                    oninput={let s = state.name.clone(); move |e: InputEvent| s.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                    class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:border-blue-500/50 transition-all"
                    placeholder="e.g. Mobile-App"
                />
            </div>

            <div class="space-y-2">
                <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Resource Description"}</label>
                <input
                    type="text"
                    value={(*state.description).clone()}
                    oninput={let s = state.description.clone(); move |e: InputEvent| s.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                    class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:border-blue-500/50 transition-all"
                    placeholder="Brief purpose..."
                />
            </div>

            if let Some(err) = (*state.error).as_ref() {
                <div class="text-red-400 text-xs font-bold bg-red-500/10 border border-red-500/20 p-3 rounded-lg"> {err} </div>
            }

            <div class="flex gap-3 pt-4">
                <button type="submit" disabled={state.loading}
                    class="flex-1 bg-blue-600 hover:bg-blue-500 text-white py-3 rounded-xl font-bold transition-all disabled:opacity-50">
                    { if state.loading { "Syncing..." } else if props.client_id.is_some() { "Update Client" } else { "Register Client" } }
                </button>
                <button type="button" onclick={props.on_cancel.clone()}
                    class="flex-1 bg-gray-800 text-gray-300 py-3 rounded-xl font-bold transition-all">
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
