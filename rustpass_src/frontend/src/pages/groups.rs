use yew::prelude::*;
use crate::components::{DeleteConfirm, GroupForm, Modal};

#[derive(Clone, PartialEq)]
struct GroupData {
    id: i64,
    name: String,
    description: String,
}

#[component]
pub fn GroupsPage() -> Html {
    let is_create_open = use_state(|| false);
    let group_to_edit = use_state(|| None::<GroupData>);
    let group_to_delete = use_state(|| None::<GroupData>);

    let on_close_all = {
        let is_create_open = is_create_open.clone();
        let group_to_edit = group_to_edit.clone();
        let group_to_delete = group_to_delete.clone();
        Callback::from(move |_: ()| {
            is_create_open.set(false);
            group_to_edit.set(None);
            group_to_delete.set(None);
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
                    <h2 class="text-3xl font-bold tracking-tight">{"Group Management"}</h2>
                    <p class="text-gray-500 text-sm">{"Logical clusters of users with shared permission sets."}</p>
                </div>
                <button
                    onclick={let s = is_create_open.clone(); move |_| s.set(true)}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95"
                >
                    {"Create New Group"}
                </button>
            </div>

            <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
                <table class="w-full text-left border-collapse">
                    <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                        <tr>
                            <th class="px-6 py-5">{"Group Name"}</th>
                            <th class="px-6 py-5">{"Description"}</th>
                            <th class="px-6 py-5">{"Reference ID"}</th>
                            <th class="px-6 py-5 text-right">{"Operations"}</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-gray-800/50">
                        <GroupRow
                            name="BigBoss"
                            desc="group with elevated permissions"
                            id={1}
                            on_edit={let s = group_to_edit.clone(); Callback::from(move |g| s.set(Some(g)))}
                            on_delete={let s = group_to_delete.clone(); Callback::from(move |g| s.set(Some(g)))}
                        />
                        <GroupRow
                            name="Users"
                            desc="Regular users group with standard permissions"
                            id={2}
                            on_edit={let s = group_to_edit.clone(); Callback::from(move |g| s.set(Some(g)))}
                            on_delete={let s = group_to_delete.clone(); Callback::from(move |g| s.set(Some(g)))}
                        />
                    </tbody>
                </table>
            </div>

            if *is_create_open {
                <Modal title="Create New Group" on_close={on_close_modal.clone()}>
                    <GroupForm
                        realm_id={-1}
                        admin_id={-1}
                        group_id={None}
                        initial_name={None::<String>}
                        initial_description={None::<String>}
                        on_success={on_close_all.clone()}
                        on_cancel={on_close_modal.clone()}
                    />
                </Modal>
            }

            if let Some(group) = &*group_to_edit {
                <Modal title="Edit Group" on_close={on_close_modal.clone()}>
                    <GroupForm
                        realm_id={-1}
                        admin_id={-1}
                        group_id={Some(group.id)}
                        initial_name={Some(group.name.clone())}
                        initial_description={Some(group.description.clone())}
                        on_success={on_close_all.clone()}
                        on_cancel={on_close_modal.clone()}
                    />
                </Modal>
            }

            if let Some(group) = &*group_to_delete {
                <Modal title="Confirm Deletion" on_close={on_close_modal.clone()}>
                    <DeleteConfirm
                        email={group.name.clone()}
                        on_cancel={on_close_modal.clone()}
                        on_confirm={on_close_modal.clone()}
                    />
                </Modal>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct GroupRowProps {
    pub name: String,
    pub desc: String,
    pub id: i64,
    pub on_edit: Callback<GroupData>,
    pub on_delete: Callback<GroupData>,
}

#[component]
fn GroupRow(props: &GroupRowProps) -> Html {
    let on_edit = {
        let id = props.id;
        let name = props.name.clone();
        let desc = props.desc.clone();
        let callback = props.on_edit.clone();
        Callback::from(move |_| {
            callback.emit(GroupData {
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
            callback.emit(GroupData {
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
                    <code class="text-blue-400 font-mono font-bold tracking-tight bg-blue-900/10 px-2 py-1 rounded">
                        {&props.name}
                    </code>
                </div>
            </td>
            <td class="px-6 py-4 text-gray-400 text-sm italic">
                {&props.desc}
            </td>
            <td class="px-6 py-4">
                <span class="px-2 py-1 rounded bg-gray-950 border border-gray-800 text-gray-500 font-mono text-[10px]">
                    {format!("ID: {:0>3}", props.id)}
                </span>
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