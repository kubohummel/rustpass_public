use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct UserFormData {
    pub id: i64,
    pub realm_id: i64,
    pub role_id: i64,
    pub username: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Properties, PartialEq)]
pub struct UserFormProps {
    pub realm_id: i64,
    pub on_success: Callback<()>,
}

#[component]
pub fn UserForm(_props: &UserFormProps) -> Html {
    html! {
        <div class="p-4 text-gray-400">
            {"User form not yet implemented"}
        </div>
    }
}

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
                        value={user.first.clone()}
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-blue-500/50 transition-all"
                    />
                </div>
                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Last Name"}</label>
                    <input type="text"
                        value={user.last.clone()}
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
                    onclick={props.on_submit.clone()}
                    class="flex-1 bg-blue-600 hover:bg-blue-500 text-white font-bold py-3 rounded-xl shadow-lg shadow-blue-900/40 transition-all active:scale-95"
                >
                    {"Update Identity"}
                </button>
            </div>
        </form>
    }
}