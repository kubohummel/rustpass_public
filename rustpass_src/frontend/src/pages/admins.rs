use crate::components::forms::admin::AdminInviteForm;
use crate::components::{DeleteConfirm, Modal};
use crate::models::admin::{Admin, AdminRole};
use crate::utils::api::{api_delete, api_get};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct AdminsPageProps {
    pub current_admin_id: Uuid,
    pub current_realm_id: Uuid,
}

#[component]
pub fn AdminsPage(props: &AdminsPageProps) -> Html {
    let admins = use_state(Vec::<Admin>::new);
    let loading = use_state(|| true);
    let admin_to_delete = use_state(|| None::<AdminRowProps>);
    let show_invite_modal = use_state(|| false);
    let current_realm_id = props.current_realm_id;

    // Fetch admins on mount
    {
        let admins = admins.clone();
        let loading = loading.clone();
        use_effect_with(current_realm_id, move |&r_id| {
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/admin", r_id);
                if let Ok(response) = api_get(&path).await
                    && let Ok(data) = response.json::<Vec<Admin>>().await
                {
                    admins.set(data);
                }

                loading.set(false);
            });
            || ()
        });
    }

    let refresh_admins = {
        let admins = admins.clone();
        let loading = loading.clone();
        Callback::from(move |_| {
            let admins = admins.clone();
            let loading = loading.clone();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/admin", current_realm_id);
                if let Ok(response) = api_get(&path).await
                    && let Ok(data) = response.json::<Vec<Admin>>().await
                {
                    admins.set(data);
                }

                loading.set(false);
            });
        })
    };

    let on_close_all = {
        let admin_to_delete = admin_to_delete.clone();
        let show_invite_modal = show_invite_modal.clone();
        let refresh = refresh_admins.clone();
        Callback::from(move |_: ()| {
            admin_to_delete.set(None);
            show_invite_modal.set(false);
            refresh.emit(());
        })
    };

    let on_close_modal = {
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| on_close_all.emit(()))
    };

    let on_confirm_delete = {
        let admin_to_delete = admin_to_delete.clone();
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(admin) = (*admin_to_delete).as_ref() {
                let admin_id = admin.id;
                let on_close_all = on_close_all.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let path = format!("/realm/{}/admin/{}", current_realm_id, admin_id);
                    let _ = api_delete(&path).await;
                    on_close_all.emit(());
                });
            }
        })
    };

    let on_invite_click = {
        let show_invite_modal = show_invite_modal.clone();
        Callback::from(move |_: MouseEvent| {
            show_invite_modal.set(true);
        })
    };

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"Administrator Management"}</h2>
                    <p class="text-gray-500 text-sm">{"System administrators with full access privileges."}</p>
                </div>
                <button
                    onclick={on_invite_click}
                    class="bg-purple-600 hover:bg-purple-500 text-white font-bold py-3 px-6 rounded-xl shadow-lg shadow-purple-900/40 transition-all active:scale-95 flex items-center gap-2"
                >
                    <span>{"+"}</span>
                    <span>{"Invite Admin"}</span>
                </button>
            </div>

            <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
                <table class="w-full text-left border-collapse">
                    <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                        <tr>
                            <th class="px-6 py-5">{"Email Address"}</th>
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
                                            {"Loading administrators..."}
                                        </td>
                                    </tr>
                                }
                            } else if admins.is_empty() {
                                html! {
                                    <tr>
                                        <td colspan="5" class="px-6 py-8 text-center text-gray-500">
                                            {"No administrators found."}
                                        </td>
                                    </tr>
                                }
                            } else {
                                html! {
                                    <>
                                        { for (*admins).iter().map(|admin| {
                                            html! {
                                                <AdminRow
                                                    key={admin.id.to_string()}
                                                    id={admin.id}
                                                    email={admin.email.clone()}
                                                    first={admin.first_name.clone()}
                                                    last={admin.last_name.clone()}
                                                    role={admin.role.clone()}
                                                    current_admin_id={props.current_admin_id}
                                                    on_delete={
                                                        let s = admin_to_delete.clone();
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

            if let Some(admin) = &*admin_to_delete {
                <Modal title="Confirm Deletion" on_close={on_close_modal.clone()}>
                    <DeleteConfirm
                        name={admin.email.clone()}
                        entity_type="Administrator"
                        on_cancel={on_close_modal.clone()}
                        on_confirm={on_confirm_delete.clone()}
                    />
                </Modal>
            }

            if *show_invite_modal {
                <Modal title="Invite Administrator" on_close={on_close_modal.clone()}>
                    <AdminInviteForm
                        realm_id={Some(current_realm_id)}
                        admin_id={props.current_admin_id}
                        on_success={on_close_all.clone()}
                    />
                </Modal>
            }
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct AdminRowProps {
    pub id: Uuid,
    pub first: String,
    pub last: String,
    pub email: String,
    pub role: AdminRole,
    pub current_admin_id: Uuid,
    pub on_delete: Callback<AdminRowProps>,
}

#[component]
fn AdminRow(props: &AdminRowProps) -> Html {
    let (label, classes) = props.role.to_config();

    let on_delete = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_delete.emit(props.clone()))
    };

    // Don't allow deleting yourself
    let is_self = props.id == props.current_admin_id;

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
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.first}</td>
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.last}</td>
            <td class="px-6 py-4">
                <span class={format!("px-2.5 py-1 rounded-md border text-[10px] font-black tracking-wider {}", classes)}>
                    {label}
                </span>
            </td>
            <td class="px-6 py-5 text-right">
                <div class="flex justify-end items-center gap-2 opacity-40 group-hover:opacity-100 transition-opacity">
                    if !is_self {
                        <button
                            onclick={on_delete}
                            class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider px-2 py-1 transition-colors"
                        >
                            {"Delete"}
                        </button>
                    } else {
                        <span class="text-[11px] font-bold text-gray-700 uppercase tracking-wider px-2 py-1">
                            {"(You)"}
                        </span>
                    }
                </div>
            </td>
        </tr>
    }
}
