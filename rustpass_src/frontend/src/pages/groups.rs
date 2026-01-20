use crate::components::{DeleteConfirm, GroupForm, Modal};
use crate::utils::api::{api_delete, api_get};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct GroupsPageProps {
    pub current_realm_id: Uuid,
    pub current_admin_id: Uuid,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct GroupData {
    id: Uuid,
    name: String,
    description: String,
    realm_id: Uuid,
    created_by: Uuid,
}

#[component]
pub fn GroupsPage(props: &GroupsPageProps) -> Html {
    let groups = use_state(Vec::<GroupData>::new);
    let loading = use_state(|| true);
    let is_create_open = use_state(|| false);
    let group_to_edit = use_state(|| None::<GroupData>);
    let group_to_delete = use_state(|| None::<GroupData>);
    let current_realm_id = props.current_realm_id;
    let current_admin_id = props.current_admin_id;

    // Fetch groups on mount
    {
        let groups = groups.clone();
        let loading = loading.clone();
        use_effect_with(current_realm_id, move |&r_id| {
            let groups = groups.clone();
            let loading = loading.clone();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("http://127.0.0.1:8888/realm/{}/group", r_id);
                if let Ok(response) = api_get(&url).await
                    && let Ok(data) = response.json::<Vec<GroupData>>().await
                {
                    groups.set(data);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let refresh_groups = {
        let groups = groups.clone();
        let loading = loading.clone();
        let realm_id = current_realm_id;
        Callback::from(move |_| {
            let groups = groups.clone();
            let loading = loading.clone();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("http://127.0.0.1:8888/realm/{}/group", realm_id);
                if let Ok(response) = api_get(&url).await
                    && let Ok(data) = response.json::<Vec<GroupData>>().await
                {
                    groups.set(data);
                }
                loading.set(false);
            });
        })
    };

    let on_close_all = {
        let is_create_open = is_create_open.clone();
        let group_to_edit = group_to_edit.clone();
        let group_to_delete = group_to_delete.clone();
        let refresh = refresh_groups.clone();
        Callback::from(move |_: ()| {
            is_create_open.set(false);
            group_to_edit.set(None);
            group_to_delete.set(None);
            refresh.emit(());
        })
    };

    let on_close_modal = {
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| on_close_all.emit(()))
    };

    let on_confirm_delete = {
        let group_to_delete = group_to_delete.clone();
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(group) = (*group_to_delete).as_ref() {
                let group_id = group.id;
                let on_close_all = on_close_all.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = api_delete(&format!(
                        "http://127.0.0.1:8888/realm/{}/group/{}",
                        current_realm_id, group_id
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
                        {
                            if *loading {
                                html! {
                                    <tr>
                                        <td colspan="4" class="px-6 py-8 text-center text-gray-500">
                                            {"Loading groups..."}
                                        </td>
                                    </tr>
                                }
                            } else if groups.is_empty() {
                                html! {
                                    <tr>
                                        <td colspan="4" class="px-6 py-8 text-center text-gray-500">
                                            {"No groups found. Create one to get started."}
                                        </td>
                                    </tr>
                                }
                            } else {
                                html! {
                                    <>
                                        { for (*groups).iter().map(|group| {
                                            html! {
                                                <GroupRow
                                                    key={group.id.to_string()}
                                                    id={group.id}
                                                    name={group.name.clone()}
                                                    desc={group.description.clone()}
                                                    realm_id={group.realm_id}
                                                    created_by={group.created_by}
                                                    on_edit={
                                                        let s = group_to_edit.clone();
                                                        Callback::from(move |g| s.set(Some(g)))
                                                    }
                                                    on_delete={
                                                        let s = group_to_delete.clone();
                                                        Callback::from(move |g| s.set(Some(g)))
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
                <Modal title="Create New Group" on_close={on_close_modal.clone()}>
                    <GroupForm
                        realm_id={current_realm_id}
                        admin_id={current_admin_id}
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
                        realm_id={current_realm_id}
                        admin_id={current_admin_id}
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
                        name={group.name.clone()}
                        entity_type="Group"
                        on_cancel={on_close_modal.clone()}
                        on_confirm={on_confirm_delete.clone()}
                    />
                </Modal>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct GroupRowProps {
    pub id: Uuid,
    pub name: String,
    pub desc: String,
    pub realm_id: Uuid,
    pub created_by: Uuid,
    pub on_edit: Callback<GroupData>,
    pub on_delete: Callback<GroupData>,
}

#[component]
fn GroupRow(props: &GroupRowProps) -> Html {
    let on_edit = {
        let id = props.id;
        let name = props.name.clone();
        let desc = props.desc.clone();
        let realm_id = props.realm_id;
        let created_by = props.created_by;
        let callback = props.on_edit.clone();
        Callback::from(move |_| {
            callback.emit(GroupData {
                id,
                name: name.clone(),
                description: desc.clone(),
                realm_id,
                created_by,
            });
        })
    };

    let on_delete = {
        let id = props.id;
        let name = props.name.clone();
        let desc = props.desc.clone();
        let realm_id = props.realm_id;
        let created_by = props.created_by;
        let callback = props.on_delete.clone();
        Callback::from(move |_| {
            callback.emit(GroupData {
                id,
                name: name.clone(),
                description: desc.clone(),
                realm_id,
                created_by,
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
