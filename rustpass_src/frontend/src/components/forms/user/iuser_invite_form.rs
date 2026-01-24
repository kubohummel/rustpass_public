use crate::pages::user::hooks::use_user_invite_logic;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct UserInviteFormProps {
    pub realm_id: Uuid,
    pub admin_id: Uuid,
    pub on_success: Callback<()>,
}
#[component]
pub fn UserInviteForm(props: &UserInviteFormProps) -> Html {
    let state = use_user_invite_logic(props.realm_id, props.admin_id, props.on_success.clone());

    html! {
        <form onsubmit={state.on_submit} class="space-y-6">
            <div class="space-y-2">
                <label class="text-[10px] font-black text-blue-500 uppercase tracking-widest">{"Email Address"}</label>
                <div class="relative group">
                    <span class="absolute left-4 top-1/2 -translate-y-1/2 text-blue-500 font-bold">{"@"}</span>
                    <input
                        type="email" required=true
                        value={(*state.email).clone()}
                        oninput={let s = state.email.clone(); move |e: InputEvent| s.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                        class="w-full bg-blue-900/10 border border-blue-500/20 rounded-xl py-3 pl-10 pr-4 text-blue-400 font-mono text-[15px] focus:outline-none focus:border-blue-500 transition-all shadow-inner"
                        placeholder="user@example.com" />
                </div>
            </div>

            <div class="grid grid-cols-2 gap-4">
                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"First Name"}</label>
                    <input
                        type="text" required=true
                        value={(*state.first_name).clone()}
                        oninput={let s = state.first_name.clone(); move |e: InputEvent| s.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 transition-all"
                        placeholder="John" />
                </div>

                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Last Name"}</label>
                    <input
                        type="text" required=true
                        value={(*state.last_name).clone()}
                        oninput={let s = state.last_name.clone(); move |e: InputEvent| s.set(e.target_unchecked_into::<web_sys::HtmlInputElement>().value())}
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 transition-all"
                        placeholder="Doe" />
                </div>
            </div>

            <button type="submit" disabled={state.is_loading}
                class="w-full bg-blue-600 hover:bg-blue-500 text-white font-bold py-4 rounded-xl shadow-lg transition-all active:scale-95 disabled:opacity-50">
                {if state.is_loading { "Sending Invitation..." } else { "Send Invitation Link" }}
            </button>
        </form>
    }
}
