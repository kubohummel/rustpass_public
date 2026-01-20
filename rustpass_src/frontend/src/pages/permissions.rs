use crate::components::{DeleteConfirm, Modal, PermissionForm};
use crate::utils::api::{api_delete, api_get};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PermissionsPageProps {
    pub current_admin_id: Uuid,
    pub current_realm_id: Uuid,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct PermissionData {
    id: Uuid,
    name: String,
    description: String,
    realm_id: Uuid,
    created_by: Option<Uuid>,
}

#[component]
pub fn PermissionsPage(props: &PermissionsPageProps) -> Html {
    let permissions = use_state(Vec::<PermissionData>::new);
    let loading = use_state(|| true);
    let is_create_open = use_state(|| false);
    let perm_to_edit = use_state(|| None::<PermissionData>);
    let perm_to_delete = use_state(|| None::<PermissionData>);
    let current_realm_id = props.current_realm_id;
    let current_admin_id = props.current_admin_id;

    // Fetch permissions on mount
    {
        let permissions = permissions.clone();
        let loading = loading.clone();
        use_effect_with(current_realm_id, move |&r_id| {
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("http://127.0.0.1:8888/realm/{}/permission", r_id);
                if let Ok(response) = api_get(&url).await
                    && let Ok(data) = response.json::<Vec<PermissionData>>().await
                {
                    permissions.set(data);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let refresh_permissions = {
        let permissions = permissions.clone();
        let loading = loading.clone();
        Callback::from(move |_| {
            let permissions = permissions.clone();
            let loading = loading.clone();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!(
                    "http://127.0.0.1:8888/realm/{}/permission",
                    current_realm_id
                );
                if let Ok(response) = api_get(&url).await
                    && let Ok(data) = response.json::<Vec<PermissionData>>().await
                {
                    permissions.set(data);
                }

                loading.set(false);
            });
        })
    };

    let on_close_all = {
        let is_create_open = is_create_open.clone();
        let perm_to_edit = perm_to_edit.clone();
        let perm_to_delete = perm_to_delete.clone();
        let refresh = refresh_permissions.clone();
        Callback::from(move |_: ()| {
            is_create_open.set(false);
            perm_to_edit.set(None);
            perm_to_delete.set(None);
            refresh.emit(());
        })
    };

    let on_close_modal = {
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| on_close_all.emit(()))
    };

    let on_confirm_delete = {
        let perm_to_delete = perm_to_delete.clone();
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(perm) = (*perm_to_delete).as_ref() {
                let perm_id = perm.id;
                let on_close_all = on_close_all.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = api_delete(&format!(
                        "http://127.0.0.1:8888/realm/{}/permission/{}",
                        current_realm_id, perm_id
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
                    <h2 class="text-3xl font-bold tracking-tight">{"Permission Catalog"}</h2>
                    <p class="text-gray-500 text-sm">{"Granular access keys available within the realm."}</p>
                </div>
                <button
                    onclick={let s = is_create_open.clone(); move |_| s.set(true)}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95"
                >
                    {"Add Permission"}
                </button>
            </div>

            <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm shadow-2xl">
                <table class="w-full text-left border-collapse">
                    <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                        <tr>
                            <th class="px-6 py-5">{"Permission Key"}</th>
                            <th class="px-6 py-5">{"Description"}</th>
                            <th class="px-6 py-5">{"Usage Counts"}</th>
                            <th class="px-6 py-5 text-right">{"Operations"}</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-gray-800/50">
                        {
                            if *loading {
                                html! {
                                    <tr>
                                        <td colspan="4" class="px-6 py-8 text-center text-gray-500">
                                            {"Loading permissions..."}
                                        </td>
                                    </tr>
                                }
                            } else if permissions.is_empty() {
                                html! {
                                    <tr>
                                        <td colspan="4" class="px-6 py-8 text-center text-gray-500">
                                            {"No permissions found. Create one to get started."}
                                        </td>
                                    </tr>
                                }
                            } else {
                                html! {
                                    <>
                                        { for (*permissions).iter().map(|perm| {
                                            html! {
                                                <PermissionRow
                                                    key={perm.id.to_string()}
                                                    id={perm.id}
                                                    name={perm.name.clone()}
                                                    desc={perm.description.clone()}
                                                    groups=0
                                                    users=0
                                                    realm_id={perm.realm_id}
                                                    on_edit={
                                                        let s = perm_to_edit.clone();
                                                        Callback::from(move |p| s.set(Some(p)))
                                                    }
                                                    on_delete={
                                                        let s = perm_to_delete.clone();
                                                        Callback::from(move |p| s.set(Some(p)))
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

            if *is_create_open {
                <Modal title="Create New Permission" on_close={on_close_modal.clone()}>
                    <PermissionForm
                        realm_id={current_realm_id}
                        admin_id={current_admin_id}
                        permission_id={None}
                        initial_name={None::<String>}
                        initial_description={None::<String>}
                        on_success={on_close_all.clone()}
                        on_cancel={on_close_modal.clone()}
                    />
                </Modal>
            }

            if let Some(perm) = &*perm_to_edit {
                <Modal title="Edit Permission" on_close={on_close_modal.clone()}>
                    <PermissionForm
                        realm_id={current_realm_id}
                        admin_id={current_admin_id}
                        permission_id={Some(perm.id)}
                        initial_name={Some(perm.name.clone())}
                        initial_description={Some(perm.description.clone())}
                        on_success={on_close_all.clone()}
                        on_cancel={on_close_modal.clone()}
                    />
                </Modal>
            }

            if let Some(perm) = &*perm_to_delete {
                <Modal title="Confirm Deletion" on_close={on_close_modal.clone()}>
                    <DeleteConfirm
                        name={perm.name.clone()}
                        entity_type="Permission"
                        on_cancel={on_close_modal.clone()}
                        on_confirm={on_confirm_delete.clone()}
                    />
                </Modal>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct PermRowProps {
    pub id: Uuid,
    pub name: String,
    pub desc: String,
    pub groups: i32,
    pub users: i32,
    pub realm_id: Uuid,
    pub on_edit: Callback<PermissionData>,
    pub on_delete: Callback<PermissionData>,
}

#[component]
fn PermissionRow(props: &PermRowProps) -> Html {
    let on_edit = {
        let id = props.id;
        let name = props.name.clone();
        let desc = props.desc.clone();
        let current_realm_id = props.realm_id;
        let callback = props.on_edit.clone();
        Callback::from(move |_| {
            callback.emit(PermissionData {
                id,
                name: name.clone(),
                description: desc.clone(),
                realm_id: current_realm_id,
                created_by: None,
            });
        })
    };

    let on_delete = {
        let id = props.id;
        let name = props.name.clone();
        let desc = props.desc.clone();
        let current_realm_id = props.realm_id;
        let callback = props.on_delete.clone();
        Callback::from(move |_| {
            callback.emit(PermissionData {
                id,
                name: name.clone(),
                description: desc.clone(),
                realm_id: current_realm_id,
                created_by: None,
            });
        })
    };

    html! {
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors">
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="text-blue-500 font-bold">{"#"}</span>
                    <code class="text-blue-400 font-mono font-bold tracking-tight">
                        {&props.name}
                    </code>
                </div>
            </td>
            <td class="px-6 py-4 text-gray-400 text-sm italic">
                {&props.desc}
            </td>
            <td class="px-6 py-4">
                <div class="flex gap-4 items-center">
                    <div class="flex flex-col">
                        <span class="text-[9px] text-gray-600 uppercase font-black tracking-tighter">{"Groups"}</span>
                        <span class="text-gray-300 font-mono text-xs">{props.groups}</span>
                    </div>
                    <div class="w-px h-6 bg-gray-800" />
                    <div class="flex flex-col">
                        <span class="text-[9px] text-gray-600 uppercase font-black tracking-tighter">{"Users"}</span>
                        <span class="text-gray-300 font-mono text-xs">{props.users}</span>
                    </div>
                </div>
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
