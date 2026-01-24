use crate::{
    models::admin::{AdminRole, InviteAdminDto},
    utils::api::api_post,
};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AdminInviteFormProps {
    pub realm_id: Option<Uuid>,
    pub admin_id: Uuid,
    pub on_success: Callback<()>,
}

#[component]
pub fn AdminInviteForm(props: &AdminInviteFormProps) -> Html {
    let email_ref = use_node_ref();
    let first_name_ref = use_node_ref();
    let last_name_ref = use_node_ref();
    let is_loading = use_state(|| false);
    let selected_role = use_state(|| AdminRole::Admin);

    let on_submit = {
        let email_ref = email_ref.clone();
        let first_name_ref = first_name_ref.clone();
        let last_name_ref = last_name_ref.clone();
        let realm_id = props.realm_id;
        let admin_id = props.admin_id;
        let on_success = props.on_success.clone();
        let is_loading = is_loading.clone();
        let selected_role = selected_role.clone();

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

            let dto = InviteAdminDto {
                email,
                first_name,
                last_name,
                invited_by: admin_id,
                realm_id,
                role: (*selected_role).clone(),
            };

            let on_success = on_success.clone();
            let is_loading = is_loading.clone();
            let r_id = realm_id;

            wasm_bindgen_futures::spawn_local(async move {
                let path = if let Some(rid) = r_id {
                    format!("/realm/{}/admin/invite", rid)
                } else {
                    "/admin/invite".to_string()
                };
                let resp = api_post(&path, &dto).await;

                is_loading.set(false);
                if let Ok(r) = resp
                    && r.ok()
                {
                    on_success.emit(());
                }
            });
        })
    };

    let on_role_change = {
        let selected_role = selected_role.clone();
        Callback::from(move |e: Event| {
            let target: web_sys::HtmlSelectElement = e.target_unchecked_into();
            let role = match target.value().as_str() {
                "system_admin" => AdminRole::SystemAdmin,
                _ => AdminRole::Admin,
            };
            selected_role.set(role);
        })
    };

    html! {
        <form onsubmit={on_submit} class="space-y-6">
            <div class="space-y-2">
                <label class="text-[10px] font-black text-purple-500 uppercase tracking-widest">{"Email Address"}</label>
                <div class="relative group">
                    <span class="absolute left-4 top-1/2 -translate-y-1/2 text-purple-500 font-bold">{"@"}</span>
                    <input ref={email_ref} type="email" required=true
                        class="w-full bg-purple-900/10 border border-purple-500/20 rounded-xl py-3 pl-10 pr-4 text-purple-400 font-mono text-[15px] focus:outline-none focus:border-purple-500 transition-all shadow-inner"
                        placeholder="admin@example.com" />
                </div>
            </div>

            <div class="grid grid-cols-2 gap-4">
                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"First Name"}</label>
                    <input ref={first_name_ref} type="text" required=true
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 transition-all"
                        placeholder="Jane" />
                </div>

                <div class="space-y-2">
                    <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Last Name"}</label>
                    <input ref={last_name_ref} type="text" required=true
                        class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 transition-all"
                        placeholder="Smith" />
                </div>
            </div>

            <div class="space-y-2">
                <label class="text-[10px] font-black text-gray-500 uppercase tracking-widest">{"Admin Role"}</label>
                <select onchange={on_role_change}
                    class="w-full bg-gray-950 border border-gray-800 rounded-xl py-3 px-4 text-gray-300 focus:outline-none focus:border-gray-600 transition-all">
                    <option value="admin" selected={*selected_role == AdminRole::Admin}>{"Admin"}</option>
                    <option value="system_admin" selected={*selected_role == AdminRole::SystemAdmin}>{"System Admin"}</option>
                </select>
            </div>

            <button type="submit" disabled={*is_loading}
                class="w-full bg-purple-600 hover:bg-purple-500 text-white font-bold py-4 rounded-xl shadow-lg shadow-purple-900/40 transition-all active:scale-95 disabled:opacity-50">
                {if *is_loading { "Sending Invitation..." } else { "Send Admin Invitation" }}
            </button>
        </form>
    }
}
