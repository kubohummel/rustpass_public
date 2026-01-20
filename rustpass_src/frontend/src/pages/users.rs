use crate::components::{DeleteConfirm, Modal, UserForm, UserInviteForm};
use crate::utils::api::{api_delete, api_get};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct UsersPageProps {
    pub current_admin_id: Uuid,
    pub current_realm_id: Uuid,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct UserData {
    id: Uuid,
    realm_id: Uuid,
    role_id: i64,
    username: String,
    email: String,
    first_name: String,
    last_name: String,
}

#[component]
pub fn UsersPage(props: &UsersPageProps) -> Html {
    let users = use_state(Vec::<UserData>::new);
    let loading = use_state(|| true);
    let is_invite_open = use_state(|| false);
    let user_to_edit = use_state(|| None::<UserRowProps>);
    let user_to_delete = use_state(|| None::<UserRowProps>);
    let current_realm_id = props.current_realm_id;

    // Fetch users on mount
    {
        let users = users.clone();
        let loading = loading.clone();
        use_effect_with(current_realm_id, move |&r_id| {
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("http://127.0.0.1:8888/realm/{}/user", r_id);
                if let Ok(response) = api_get(&url).await
                    && let Ok(data) = response.json::<Vec<UserData>>().await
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
                let url = format!("http://127.0.0.1:8888/realm/{}/user", current_realm_id);
                if let Ok(response) = api_get(&url).await
                    && let Ok(data) = response.json::<Vec<UserData>>().await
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
        let refresh = refresh_users.clone();
        Callback::from(move |_: ()| {
            is_invite_open.set(false);
            user_to_edit.set(None);
            user_to_delete.set(None);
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
                    let _ = api_delete(&format!(
                        "http://127.0.0.1:8888/realm/{}/user/{}",
                        current_realm_id, user_id
                    ))
                    .await;
                    on_close_all.emit(());
                });
            }
        })
    };

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"Identity Management"}</h2>
                    <p class="text-gray-500 text-sm">{"Active users within the current cryptographic realm."}</p>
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
                            <th class="px-6 py-5">{"Username"}</th>
                            <th class="px-6 py-5">{"First Name"}</th>
                            <th class="px-6 py-5">{"Last Name"}</th>
                            <th class="px-6 py-5">{"Access Level"}</th>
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
                                                    username={user.username.clone()}
                                                    email={user.email.clone()}
                                                    first={user.first_name.clone()}
                                                    last={user.last_name.clone()}
                                                    role_id={user.role_id}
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
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct UserRowProps {
    pub id: Uuid,
    pub username: String,
    pub first: String,
    pub last: String,
    pub email: String,
    pub role_id: i64,
    pub on_edit: Callback<UserRowProps>,
    pub on_delete: Callback<UserRowProps>,
}

#[component]
fn UserRow(props: &UserRowProps) -> Html {
    let role = UserRole::from(props.role_id);
    let (label, classes) = role.to_config();

    let on_edit = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_edit.emit(props.clone()))
    };

    let on_delete = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_delete.emit(props.clone()))
    };

    html! {
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors">
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="text-blue-500 font-bold">{"@"}</span>
                    <code class="text-blue-400 font-mono font-bold tracking-tight bg-blue-900/10 px-2 py-1 rounded">
                        {&props.email}
                    </code>
                </div>
            </td>
            <td class="px-6 py-5 font-mono text-gray-400">
                <span class="text-gray-600 mr-1">{"u/"}</span>
                {&props.username}
            </td>
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.first}</td>
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.last}</td>
            <td class="px-6 py-4">
                <span class={format!("px-2.5 py-1 rounded-md border text-[10px] font-black tracking-wider {}", classes)}>
                    {label}
                </span>
            </td>
            <td class="px-6 py-5 text-right">
                <div class="flex justify-end items-center gap-2 opacity-40 group-hover:opacity-100 transition-opacity">
                    <button
                        onclick={on_edit}
                        class="text-[11px] font-bold text-gray-500 hover:text-blue-400 uppercase tracking-wider px-2 py-1 transition-colors"
                    >
                        {"Edit"}
                    </button>
                    <div class="w-px h-3 bg-gray-800"></div>
                    <button
                        onclick={on_delete}
                        class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider px-2 py-1 transition-colors"
                    >
                        {"Delete"}
                    </button>
                </div>
            </td>
        </tr>
    }
}

#[derive(PartialEq, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    SystemAdmin,
    Admin,
    User,
    Unknown(i64),
}

impl From<i64> for UserRole {
    fn from(id: i64) -> Self {
        match id {
            1 => Self::SystemAdmin,
            2 => Self::Admin,
            3 => Self::User,
            other => Self::Unknown(other),
        }
    }
}

impl UserRole {
    pub fn to_config(&self) -> (&'static str, &'static str) {
        match self {
            Self::SystemAdmin => (
                "SYSTEM ADMIN",
                "text-purple-400 border-purple-900/50 bg-purple-950/30",
            ),
            Self::Admin => ("ADMIN", "text-blue-400 border-blue-900/50 bg-blue-950/30"),
            Self::User => ("USER", "text-gray-400 border-gray-800 bg-gray-900/30"),
            Self::Unknown(_) => (
                "UNKNOWN",
                "text-yellow-600 border-yellow-900/20 bg-yellow-950/10",
            ),
        }
    }
}
