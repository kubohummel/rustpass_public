use crate::pages::user::UserRowProps;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct UserFormProps {
    pub user: UserRowProps,
    pub on_submit: Callback<(String, String)>,
    pub on_cancel: Callback<MouseEvent>,
}

#[component]
pub fn UserForm(props: &UserFormProps) -> Html {
    let user = &props.user;
    let first_name = use_state(|| props.user.first.clone());
    let last_name = use_state(|| props.user.last.clone());

    let on_save_click = {
        let on_submit = props.on_submit.clone();
        let first = first_name.clone();
        let last = last_name.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            on_submit.emit(((*first).clone(), (*last).clone()));
        })
    };

    html! {
        <form class="space-y-6" onsubmit={Callback::from(|e: SubmitEvent| e.prevent_default())}>
            <div class="space-y-2">
                <label class="text-[10px] font-black text-blue-500 uppercase tracking-widest">{"Primary Identifier (Email)"}</label>
                <div class="relative group">
                    <span class="absolute left-4 top-1/2 -translate-y-1/2 text-blue-500 font-bold">{"@"}</span>
                    <input type="email"
                        value={user.email.clone()}
                        disabled=true
                        class="w-full bg-blue-900/5 border border-blue-500/10 rounded-xl py-3 pl-10 pr-4 text-blue-400/50 font-mono text-[15px] cursor-not-allowed"
                    />
                </div>
            </div>

            <div class="grid grid-cols-2 gap-4">
                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"First Name"}</label>
                    <input type="text"
                        value={(*first_name).clone()}
                        oninput={let f = first_name.clone(); move |e: InputEvent| f.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-blue-500/50 transition-all"
                    />
                </div>
                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Last Name"}</label>
                    <input type="text"
                        value={(*last_name).clone()}
                        oninput={let f = last_name.clone(); move |e: InputEvent| f.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-blue-500/50 transition-all"
                    />
                </div>
            </div>

            <div class="pt-4 flex gap-3">
                <button
                    type="button"
                    onclick={props.on_cancel.clone()}
                    class="flex-1 bg-gray-800 hover:bg-gray-700 text-gray-300 font-bold py-3 rounded-xl transition-all"
                >
                    {"Cancel"}
                </button>
                <button
                    type="submit"
                    onclick={on_save_click}
                    class="flex-1 bg-blue-600 hover:bg-blue-500 text-white font-bold py-3 rounded-xl shadow-lg shadow-blue-900/40 transition-all active:scale-95"
                >
                    {"Update Identity"}
                </button>
            </div>
        </form>
    }
}
