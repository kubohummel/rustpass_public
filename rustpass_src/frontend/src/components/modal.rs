use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ModalProps {
    pub title: String,
    pub children: Html,
    pub on_close: Callback<MouseEvent>,
}

#[component]
pub fn Modal(props: &ModalProps) -> Html {
    html! {
        <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm animate-in fade-in duration-200">
            <div class="bg-gray-900 border border-gray-800 w-full max-w-lg rounded-3xl shadow-2xl overflow-hidden animate-in zoom-in-95 duration-200">
                <div class="flex justify-between items-center px-8 py-6 border-b border-gray-800">
                    <h3 class="text-xl font-bold text-white tracking-tight">{&props.title}</h3>
                    <button onclick={&props.on_close} class="text-gray-500 hover:text-white transition-colors">
                        <span class="text-2xl">{"×"}</span>
                    </button>
                </div>
                <div class="p-8">
                    {props.children.clone()}
                </div>
            </div>
        </div>
    }
}
