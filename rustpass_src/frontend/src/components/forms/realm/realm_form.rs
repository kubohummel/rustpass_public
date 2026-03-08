use crate::models::realm::Realm;
use crate::pages::realm::hooks::use_realm_form_logic;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct RealmFormProps {
    pub realm: Option<Realm>,
    pub on_success: Callback<()>,
    pub on_cancel: Callback<()>,
}

#[component]
pub fn RealmForm(props: &RealmFormProps) -> Html {
    let state = use_realm_form_logic(props.realm.clone(), props.on_success.clone());

    let label_css = "text-[10px] font-black text-gray-500 uppercase tracking-widest block mb-2";
    let input_css = "w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:border-blue-500/50 transition-all outline-none text-sm";

    html! {
        <form onsubmit={state.on_submit} class="space-y-6">
            <h3 class="text-lg font-bold text-white mb-2">
                { if props.realm.is_some() { "Edit Realm" } else { "Create New Realm" } }
            </h3>

            <div class="space-y-2">
                <label class={label_css}>{"Realm Name"}</label>
                <input
                    type="text"
                    value={(*state.name).clone()}
                    oninput={let n = state.name.clone(); move |e: InputEvent| n.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                    class={input_css}
                    placeholder="e.g. Production"
                    disabled={*state.loading}
                />
            </div>

            <div class="space-y-2">
                <label class={label_css}>{"Description"}</label>
                <textarea
                    value={(*state.description).clone()}
                    oninput={let d = state.description.clone(); move |e: InputEvent| d.set(e.target_unchecked_into::<web_sys::HtmlTextAreaElement>().value())}
                    class={format!("{} min-h-[100px] resize-none", input_css)}
                    placeholder="What is this realm for?"
                    disabled={*state.loading}
                />
            </div>

            if let Some(err) = (*state.error).as_ref() {
                <div class="text-red-400 text-[11px] font-bold bg-red-500/5 border border-red-500/20 p-4 rounded-xl flex items-center gap-2">
                    <span class="w-1.5 h-1.5 rounded-full bg-red-500 animate-pulse" />
                    {err}
                </div>
            }

            <div class="flex gap-3 pt-4">
                <button type="submit" disabled={*state.loading}
                    class="flex-[2] bg-blue-600 hover:bg-blue-500 text-white py-3.5 rounded-xl font-bold transition-all disabled:opacity-50 active:scale-[0.98]">
                    { if *state.loading { "Saving..." } else { "Save Realm" } }
                </button>
                <button type="button" onclick={let c = props.on_cancel.clone(); move |_| c.emit(())}
                    class="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 py-3.5 rounded-xl font-bold transition-all active:scale-[0.98]">
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
