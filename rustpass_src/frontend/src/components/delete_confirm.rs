use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DeleteProps {
    pub name: String,
    pub entity_type: String,
    pub on_cancel: Callback<MouseEvent>,
    pub on_confirm: Callback<MouseEvent>,
}

#[component]
pub fn DeleteConfirm(props: &DeleteProps) -> Html {
    html! {
        <div class="text-center space-y-6">
            <div class="w-16 h-16 bg-red-900/20 border border-red-500/20 rounded-full flex items-center justify-center mx-auto shadow-[0_0_15px_rgba(239,68,68,0.1)]">
                <span class="text-red-500 text-2xl font-black">{"!"}</span>
            </div>
            <div>
                <h4 class="text-xl font-bold text-white tracking-tight">{format!("Delete {}?", props.entity_type)}</h4>
                <p class="text-gray-500 text-sm mt-2">
                    {"Are you sure you want to remove "}
                    <code class="text-red-400 font-mono font-bold bg-red-900/10 px-2 py-0.5 rounded">
                        {&props.name}
                    </code>
                    {"? This action is irreversible."}
                </p>
            </div>
            <div class="flex gap-3 pt-2">
                <button onclick={&props.on_cancel} class="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 font-bold py-3 rounded-xl transition-all">
                    {"Cancel"}
                </button>
                <button onclick={&props.on_confirm} class="flex-1 bg-red-600 hover:bg-red-500 text-white font-bold py-3 rounded-xl shadow-lg shadow-red-900/40 transition-all active:scale-95">
                    {format!("Delete {}", props.entity_type)}
                </button>
            </div>
        </div>
    }
}
