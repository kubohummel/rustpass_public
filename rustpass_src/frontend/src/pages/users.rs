use crate::components::forms::user::user_details_modal::UserDetailsModal;
use crate::components::modal::ModalSize;
use crate::components::{DeleteConfirm, Modal, UserForm, UserInviteForm};
use crate::models::user::User;
use crate::utils::api::{api_delete, api_get};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct UsersPageProps {
    pub current_admin_id: Uuid,
    pub current_realm_id: Uuid,
}

#[component]
pub fn UsersPage(props: &UsersPageProps) -> Html {
    let users = use_state(Vec::<User>::new);
    let loading = use_state(|| true);
    let is_invite_open = use_state(|| false);
    let user_to_edit = use_state(|| None::<UserRowProps>);
    let user_to_delete = use_state(|| None::<UserRowProps>);
    let user_to_view = use_state(|| None::<UserRowProps>);
    let current_realm_id = props.current_realm_id;

    // Fetch users on mount
    {
        let users = users.clone();
        let loading = loading.clone();
        use_effect_with(current_realm_id, move |&r_id| {
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/user", r_id);
                if let Ok(response) = api_get(&path).await
                    && let Ok(data) = response.json::<Vec<User>>().await
                {
                    users.set(data);
                }

                loading.set(false);
            });
            || ()
        });
    }

    let refresh_users = {
        let users = users.clone();
        let loading = loading.clone();
        Callback::from(move |_| {
            let users = users.clone();
            let loading = loading.clone();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/user", current_realm_id);
                if let Ok(response) = api_get(&path).await
                    && let Ok(data) = response.json::<Vec<User>>().await
                {
                    users.set(data);
                }

                loading.set(false);
            });
        })
    };

    let on_close_all = {
        let is_invite_open = is_invite_open.clone();
        let user_to_edit = user_to_edit.clone();
        let user_to_delete = user_to_delete.clone();
        let user_to_view = user_to_view.clone();
        let refresh = refresh_users.clone();
        Callback::from(move |_: ()| {
            is_invite_open.set(false);
            user_to_edit.set(None);
            user_to_delete.set(None);
            user_to_view.set(None);
            refresh.emit(());
        })
    };

    let on_close_modal = {
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| on_close_all.emit(()))
    };

    let on_confirm_delete = {
        let user_to_delete = user_to_delete.clone();
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(user) = (*user_to_delete).as_ref() {
                let user_id = user.id;
                let on_close_all = on_close_all.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let path = format!("/realm/{}/user/{}", current_realm_id, user_id);
                    let _ = api_delete(&path).await;
                    on_close_all.emit(());
                });
            }
        })
    };

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"User Management"}</h2>
                    <p class="text-gray-500 text-sm">{"End users within the current realm (no login access)."}</p>
                </div>
                <button
                    onclick={let s = is_invite_open.clone(); move |_| s.set(true)}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95"
                >
                    {"Invite New User"}
                </button>
            </div>

            <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
                <table class="w-full text-left border-collapse">
                    <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                        <tr>
                            <th class="px-6 py-5">{"Email Address"}</th>
                            <th class="px-6 py-5">{"First Name"}</th>
                            <th class="px-6 py-5">{"Last Name"}</th>
                            <th class="px-6 py-5 text-right">{"Operations"}</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-gray-800/50">
                        {
                            if *loading {
                                html! {
                                    <tr>
                                        <td colspan="5" class="px-6 py-8 text-center text-gray-500">
                                            {"Loading users..."}
                                        </td>
                                    </tr>
                                }
                            } else if users.is_empty() {
                                html! {
                                    <tr>
                                        <td colspan="5" class="px-6 py-8 text-center text-gray-500">
                                            {"No users found. Invite someone to get started."}
                                        </td>
                                    </tr>
                                }
                            } else {
                                html! {
                                    <>
                                        { for (*users).iter().map(|user| {
                                            html! {
                                                <UserRow
                                                    key={user.id.to_string()}
                                                    id={user.id}
                                                    email={user.email.clone()}
                                                    first={user.first_name.clone()}
                                                    last={user.last_name.clone()}
                                                    on_view={
                                                        let s = user_to_view.clone();
                                                        Callback::from(move |u| s.set(Some(u)))
                                                    }
                                                    on_edit={
                                                        let s = user_to_edit.clone();
                                                        Callback::from(move |u| s.set(Some(u)))
                                                    }
                                                    on_delete={
                                                        let s = user_to_delete.clone();
                                                        Callback::from(move |u| s.set(Some(u)))
                                                    }
                                                />
                                            }
                                        })}
                                    </>
                                }
                            }
                        }
                    </tbody>
                </table>
            </div>

            if *is_invite_open {
                <Modal title="Invite New Identity" on_close={on_close_modal.clone()}>
                    <UserInviteForm realm_id={current_realm_id} admin_id={props.current_admin_id} on_success={on_close_all.clone()} />
                </Modal>
            }

            if let Some(user) = &*user_to_edit {
                <Modal title="Edit Identity" on_close={on_close_modal.clone()}>
                    <UserForm user={user.clone()} on_submit={on_close_modal.clone()} on_cancel={on_close_modal.clone()} />
                </Modal>
            }

            if let Some(user) = &*user_to_delete {
                <Modal title="Confirm Deletion" on_close={on_close_modal.clone()}>
                    <DeleteConfirm
                        name={user.email.clone()}
                        entity_type="User"
                        on_cancel={on_close_modal.clone()}
                        on_confirm={on_confirm_delete.clone()}
                    />
                </Modal>
            }

            if let Some(user) = &*user_to_view {
                <Modal title="User Details" size={ModalSize::Large} on_close={on_close_modal.clone()}>
                    <UserDetailsModal
                        realm_id={current_realm_id}
                        user_id={user.id}
                        user_name={user.email.clone()}
                        on_close={on_close_modal.clone()}
                    />
                </Modal>
            }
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
