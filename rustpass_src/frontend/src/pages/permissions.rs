use yew::prelude::*;
use crate::components::{DeleteConfirm, Modal, PermissionForm};

#[derive(Clone, PartialEq)]
struct PermissionData {
    id: i64,
    name: String,
    description: String,
}

#[component]
pub fn PermissionsPage() -> Html {
    let is_create_open = use_state(|| false);
    let perm_to_edit = use_state(|| None::<PermissionData>);
    let perm_to_delete = use_state(|| None::<PermissionData>);

    let on_close_all = {
        let is_create_open = is_create_open.clone();
        let perm_to_edit = perm_to_edit.clone();
        let perm_to_delete = perm_to_delete.clone();
        Callback::from(move |_: ()| {
            is_create_open.set(false);
            perm_to_edit.set(None);
            perm_to_delete.set(None);
        })
    };

    let on_close_modal = {
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| on_close_all.emit(()))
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
                        <PermissionRow
                            id={1}
                            name="manage_users"
                            desc="Permission to manage users"
                            groups=1
                            users=1
                            on_edit={let s = perm_to_edit.clone(); Callback::from(move |p| s.set(Some(p)))}
                            on_delete={let s = perm_to_delete.clone(); Callback::from(move |p| s.set(Some(p)))}
                        />
                        <PermissionRow
                            id={2}
                            name="view_reports"
                            desc="Permission to view reports"
                            groups=2
                            users=1
                            on_edit={let s = perm_to_edit.clone(); Callback::from(move |p| s.set(Some(p)))}
                            on_delete={let s = perm_to_delete.clone(); Callback::from(move |p| s.set(Some(p)))}
                        />
                        <PermissionRow
                            id={3}
                            name="edit_settings"
                            desc="Permission to edit settings"
                            groups=1
                            users=1
                            on_edit={let s = perm_to_edit.clone(); Callback::from(move |p| s.set(Some(p)))}
                            on_delete={let s = perm_to_delete.clone(); Callback::from(move |p| s.set(Some(p)))}
                        />
                    </tbody>
                </table>
            </div>

            if *is_create_open {
                <Modal title="Create New Permission" on_close={on_close_modal.clone()}>
                    <PermissionForm
                        realm_id={-1}
                        admin_id={-1}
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
                        realm_id={-1}
                        admin_id={-1}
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
                        email={perm.name.clone()}
                        on_cancel={on_close_modal.clone()}
                        on_confirm={on_close_modal.clone()}
                    />
                </Modal>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct PermRowProps {
    pub id: i64,
    pub name: String,
    pub desc: String,
    pub groups: i32,
    pub users: i32,
    pub on_edit: Callback<PermissionData>,
    pub on_delete: Callback<PermissionData>,
}

#[component]
fn PermissionRow(props: &PermRowProps) -> Html {
    let on_edit = {
        let id = props.id;
        let name = props.name.clone();
        let desc = props.desc.clone();
        let callback = props.on_edit.clone();
        Callback::from(move |_| {
            callback.emit(PermissionData {
                id,
                name: name.clone(),
                description: desc.clone(),
            });
        })
    };

    let on_delete = {
        let id = props.id;
        let name = props.name.clone();
        let desc = props.desc.clone();
        let callback = props.on_delete.clone();
        Callback::from(move |_| {
            callback.emit(PermissionData {
                id,
                name: name.clone(),
                description: desc.clone(),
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
            <td class="px-6 py-4 text-right">
                <div class="flex justify-end items-center gap-3">
                    <button onclick={on_edit} class="text-gray-600 hover:text-blue-400 transition-colors px-2">{"Edit"}</button>
                    <button onclick={on_delete} class="text-gray-600 hover:text-red-500 transition-colors px-2">{"Delete"}</button>
                </div>
            </td>
        </tr>
    }
}