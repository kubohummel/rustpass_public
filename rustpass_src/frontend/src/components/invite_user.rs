use crate::{models::user::InviteUserDto, utils::api::api_post};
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
    let email_ref = use_node_ref();
    let first_name_ref = use_node_ref();
    let last_name_ref = use_node_ref();
    let username_ref = use_node_ref();
    let role_ref = use_node_ref();
    let is_loading = use_state(|| false);

    let on_submit = {
        let email_ref = email_ref.clone();
        let first_name_ref = first_name_ref.clone();
        let last_name_ref = last_name_ref.clone();
        let username_ref = username_ref.clone();
        let role_ref = role_ref.clone();
        let realm_id = props.realm_id;
        let admin_id = props.admin_id;
        let on_success = props.on_success.clone();
        let is_loading = is_loading.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            is_loading.set(true);

            let email = email_ref
                .cast::<web_sys::HtmlInputElement>()
                .unwrap()
                .value();
            let first_name = first_name_ref
                .cast::<web_sys::HtmlInputElement>()
                .unwrap()
                .value();
            let last_name = last_name_ref
                .cast::<web_sys::HtmlInputElement>()
                .unwrap()
                .value();
            let username = username_ref
                .cast::<web_sys::HtmlInputElement>()
                .unwrap()
                .value();
            let role = role_ref
                .cast::<web_sys::HtmlSelectElement>()
                .unwrap()
                .value()
                .parse::<i32>()
                .unwrap_or(3);

            let dto = InviteUserDto {
                email,
                first_name,
                last_name,
                username,
                role,
                user_id: admin_id,
                realm_id,
            };

            let on_success = on_success.clone();
            let is_loading = is_loading.clone();
            let r_id = realm_id;

            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("http://127.0.0.1:8888/realm/{}/user/invite", r_id);
                let resp = api_post(&url, &dto).await;

                is_loading.set(false);
                if let Ok(r) = resp
                    && r.ok()
                {
                    on_success.emit(());
                }
            });
        })
    };

    html! {
        <form onsubmit={on_submit} class="space-y-6">
            <div class="space-y-2">
                <label class="text-[10px] font-black text-blue-500 uppercase tracking-widest">{"Email Address"}</label>
                <div class="relative group">
                    <span class="absolute left-4 top-1/2 -translate-y-1/2 text-blue-500 font-bold">{"@"}</span>
                    <input ref={email_ref} type="email" required=true
                        class="w-full bg-blue-900/10 border border-blue-500/20 rounded-xl py-3 pl-10 pr-4 text-blue-400 font-mono text-[15px] focus:outline-none focus:border-blue-500 transition-all shadow-inner"
                        placeholder="user@example.com" />
                </div>
            </div>

            <div class="grid grid-cols-2 gap-4">
                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"First Name"}</label>
                    <input ref={first_name_ref} type="text" required=true
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 transition-all"
                        placeholder="John" />
                </div>

                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Last Name"}</label>
                    <input ref={last_name_ref} type="text" required=true
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 transition-all"
                        placeholder="Doe" />
                </div>
            </div>

            <div class="space-y-2">
                <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Username"}</label>
                <input ref={username_ref} type="text" required=true
                    class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 font-mono focus:outline-none focus:border-gray-600 transition-all"
                    placeholder="johndoe" />
            </div>

            <div class="space-y-2">
                <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Assign Initial Role"}</label>
                <select ref={role_ref} class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 appearance-none cursor-pointer">
                    <option value="3">{"User"}</option>
                    <option value="2">{"Admin"}</option>
                </select>
            </div>

            <button type="submit" disabled={*is_loading}
                class="w-full bg-blue-600 hover:bg-blue-500 text-white font-bold py-4 rounded-xl shadow-lg shadow-blue-900/40 transition-all active:scale-95 disabled:opacity-50">
                {if *is_loading { "Sending Invitation..." } else { "Send Invitation Link" }}
            </button>
        </form>
    }
}
