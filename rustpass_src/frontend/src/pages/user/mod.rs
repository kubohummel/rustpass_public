mod user_table;
mod user_modals;

use crate::models::user::User;
use crate::utils::api::api_get;
use uuid::Uuid;
use yew::prelude::*;
use crate::pages::user::user_modals::UserModals;
use crate::pages::user::user_table::UserTable;

#[derive(Properties, PartialEq, Clone)]
pub struct UsersPageProps {
    pub admin_id: Uuid,
    pub realm_id: Uuid,
}

#[component]
pub fn UsersPage(props: &UsersPageProps) -> Html {
    let users = use_state(Vec::<User>::new);
    let loading = use_state(|| true);

    let is_invite_open = use_state(|| false);
    let user_to_edit = use_state(|| None::<UserRowProps>);
    let user_to_delete = use_state(|| None::<UserRowProps>);
    let user_to_view = use_state(|| None::<UserRowProps>);

    let realm_id = props.realm_id;

    let fetch_users = {
        let users = users.clone();
        let loading = loading.clone();
        Callback::from(move |r_id: Uuid| {
            let users = users.clone();
            let loading = loading.clone();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/user", r_id);
                if let Ok(response) = api_get(&path).await
                    && let Ok(data) = response.json::<Vec<User>>().await {
                    users.set(data);
                }
                loading.set(false);
            });
        })
    };

    // Mount / Realm change effect
    {
        let fetch = fetch_users.clone();
        use_effect_with(realm_id, move |&r_id| {
            fetch.emit(r_id);
            || ()
        });
    }

    let on_action_done = {
        let fetch = fetch_users.clone();
        let states = (is_invite_open.clone(), user_to_edit.clone(), user_to_delete.clone(), user_to_view.clone());
        Callback::from(move |_: ()| {
            states.0.set(false);
            states.1.set(None);
            states.2.set(None);
            states.3.set(None);
            fetch.emit(realm_id);
        })
    };

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"User Management"}</h2>
                    <p class="text-gray-500 text-sm">{"End users within the current realm."}</p>
                </div>
                <button
                    onclick={let s = is_invite_open.clone(); move |_| s.set(true)}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold transition-all shadow-lg active:scale-95"
                >
                    {"Invite New User"}
                </button>
            </div>

            <UserTable
                loading={*loading}
                users={(*users).clone()}
                on_view={let s = user_to_view.clone(); Callback::from(move |u| s.set(Some(u)))}
                on_edit={let s = user_to_edit.clone(); Callback::from(move |u| s.set(Some(u)))}
                on_delete={let s = user_to_delete.clone(); Callback::from(move |u| s.set(Some(u)))}
            />

            <UserModals
                realm_id={realm_id}
                admin_id={props.admin_id}
                is_invite_open={*is_invite_open}
                user_to_edit={(*user_to_edit).clone()}
                user_to_delete={(*user_to_delete).clone()}
                user_to_view={(*user_to_view).clone()}
                on_close={on_action_done}
            />
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct UserRowProps {
    pub id: Uuid,
    pub first: String,
    pub last: String,
    pub email: String,
    pub on_view: Callback<UserRowProps>,
    pub on_edit: Callback<UserRowProps>,
    pub on_delete: Callback<UserRowProps>,
}

#[component]
fn UserRow(props: &UserRowProps) -> Html {
    let on_view = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_view.emit(props.clone()))
    };

    let on_edit = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_edit.emit(props.clone()))
    };

    let on_delete = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_delete.emit(props.clone()))
    };

    html! {
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors group cursor-pointer" onclick={on_view.clone()}>
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="text-blue-500 font-bold">{"@"}</span>
                    <code class="text-blue-400 font-mono font-bold tracking-tight bg-blue-900/10 px-2 py-1 rounded">
                        {&props.email}
                    </code>
                </div>
            </td>
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.first}</td>
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.last}</td>
            <td class="px-6 py-5 text-right">
                <div class="flex justify-end items-center gap-2 opacity-40 group-hover:opacity-100 transition-opacity">
                    <button
                        onclick={let e = on_edit.clone(); move |ev: MouseEvent| { ev.stop_propagation(); e.emit(ev); }}
                        class="text-[11px] font-bold text-gray-500 hover:text-blue-400 uppercase tracking-wider px-2 py-1 transition-colors"
                    >
                        {"Edit"}
                    </button>
                    <div class="w-px h-3 bg-gray-800"></div>
                    <button
                        onclick={let d = on_delete.clone(); move |ev: MouseEvent| { ev.stop_propagation(); d.emit(ev); }}
                        class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider px-2 py-1 transition-colors"
                    >
                        {"Delete"}
                    </button>
                </div>
            </td>
        </tr>
    }
}
