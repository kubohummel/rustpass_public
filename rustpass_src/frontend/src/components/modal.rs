use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ModalProps {
    pub title: String,
    pub children: Html,
    pub on_close: Callback<MouseEvent>,
    #[prop_or_default]
    pub size: ModalSize,
}

#[derive(PartialEq, Clone, Copy)]
pub enum ModalSize {
    Standard,
    Large,
}

impl Default for ModalSize {
    fn default() -> Self {
        Self::Standard
    }
}

#[component]
pub fn Modal(props: &ModalProps) -> Html {
    let width_class = match props.size {
        ModalSize::Standard => "max-w-lg",
        ModalSize::Large => "max-w-3xl",
    };

    html! {
        <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm animate-in fade-in duration-200">
            <div class={format!("bg-gray-950 border border-gray-800 w-full {} rounded-[2rem] shadow-2xl overflow-hidden animate-in zoom-in-95 duration-200 flex flex-col max-h-[90vh]", width_class)}>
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
