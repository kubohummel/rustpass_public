use crate::pages::client::hooks::use_permission_form_logic;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PermissionCreateFormV2Props {
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<MouseEvent>,
}

#[component]
pub fn PermissionCreateFormV2(props: &PermissionCreateFormV2Props) -> Html {
    let state =
        use_permission_form_logic(props.realm_id, props.client_id, props.on_success.clone());

    let on_input = |handle: UseStateHandle<String>| {
        Callback::from(move |e: InputEvent| {
            let value = e
                .target_unchecked_into::<web_sys::HtmlInputElement>()
                .value();
            handle.set(value);
        })
    };

    let label_css = "text-[10px] font-black text-gray-500 uppercase tracking-widest block mb-2";
    let input_css = "w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:border-blue-500/50 transition-all outline-none font-mono text-sm";

    html! {
        <form onsubmit={state.on_submit} class="space-y-6">
            <div class="space-y-2">
                <label class={label_css}>{"Permission Name"}</label>
                <input
                    type="text"
                    required=true
                    value={(*state.name).clone()}
                    oninput={on_input(state.name.clone())}
                    class={input_css}
                    placeholder="e.g. users.manage"
                    disabled={state.loading}
                />
            </div>

            <div class="space-y-2">
                <label class={label_css}>{"Description"}</label>
                <input
                    type="text"
                    value={(*state.description).clone()}
                    oninput={on_input(state.description.clone())}
                    class={format!("{} font-sans", input_css)}
                    placeholder="Briefly describe what this permission allows..."
                    disabled={state.loading}
                />
            </div>

            if let Some(err) = (*state.error).as_ref() {
                <div class="text-red-400 text-[11px] font-bold bg-red-500/5 border border-red-500/20 p-4 rounded-xl flex items-center gap-2">
                    <span class="w-1.5 h-1.5 rounded-full bg-red-500 animate-pulse" />
                    {err}
                </div>
            }

            <div class="flex gap-3 pt-4">
                <button
                    type="submit"
                    disabled={state.loading}
                    class="flex-[2] bg-blue-600 hover:bg-blue-500 text-white py-3.5 rounded-xl font-bold transition-all disabled:opacity-50 active:scale-[0.98] shadow-lg shadow-blue-900/20"
                >
                    {if state.loading { "Creating..." } else { "Create Permission" }}
                </button>
                <button
                    type="button"
                    onclick={props.on_cancel.clone()}
                    disabled={state.loading}
                    class="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 py-3.5 rounded-xl font-bold transition-all active:scale-[0.98]"
                >
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
