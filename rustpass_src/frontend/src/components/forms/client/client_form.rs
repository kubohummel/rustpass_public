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

    use_effect_with(
        (
            props.initial_name.clone(),
            props.initial_description.clone(),
        ),
        {
            let name = state.name.clone();
            let desc = state.description.clone();
            move |(init_name, init_desc)| {
                if let Some(n) = init_name {
                    name.set(n.clone());
                }
                if let Some(d) = init_desc {
                    desc.set(d.clone());
                }
                || ()
            }
        },
    );

    let on_input = |handle: UseStateHandle<String>| {
        Callback::from(move |e: InputEvent| {
            handle.set(
                e.target_unchecked_into::<web_sys::HtmlInputElement>()
                    .value(),
            );
        })
    };

    let label_css = "text-[10px] font-black text-gray-500 uppercase tracking-widest block mb-2";
    let input_css = "w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:border-blue-500/50 transition-all outline-none";

    html! {
        <form onsubmit={state.on_submit} class="space-y-6">
            if let Some(id) = props.client_id {
                 <div class="space-y-2 opacity-60">
                    <label class={label_css}>{"Client Identity"}</label>
                    <div class="w-full bg-blue-900/5 border border-blue-500/10 rounded-xl py-3 px-4 text-blue-400/50 font-mono text-[13px]">
                        {id.to_string()}
                    </div>
                </div>
            }

            <div class="space-y-2">
                <label class={label_css}>{"Application Name"}</label>
                <input
                    type="text" required=true
                    value={(*state.name).clone()}
                    oninput={on_input(state.name.clone())}
                    class={input_css}
                    placeholder="e.g. Mobile-App"
                />
            </div>

            <div class="space-y-2">
                <label class={label_css}>{"Resource Description"}</label>
                <input
                    type="text"
                    value={(*state.description).clone()}
                    oninput={on_input(state.description.clone())}
                    class={input_css}
                    placeholder="Brief purpose..."
                />
            </div>

            if let Some(err) = (*state.error).as_ref() {
                <div class="text-red-400 text-xs font-bold bg-red-500/10 border border-red-500/20 p-3 rounded-lg">
                    {err}
                </div>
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
