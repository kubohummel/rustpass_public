mod admin_row;
mod admin_table;
mod hooks;

use crate::components::forms::admin::invite_admin::AdminInviteForm;
use crate::components::{DeleteConfirm, Modal};
use crate::models::admin::Admin;
use crate::pages::admin::admin_row::AdminRowProps;
use crate::pages::admin::admin_table::AdminTable;
use crate::pages::admin::hooks::use_admin_page_logic;
use crate::services::admin_service;
use uuid::Uuid;
use web_sys::MouseEvent;
use yew::{Callback, Html, Properties, component, html, use_state};

#[derive(Properties, PartialEq, Clone)]
pub struct AdminsPageProps {
    pub current_admin_id: Uuid,
    pub current_realm_id: Uuid,
}

#[component]
pub fn AdminsPage(props: &AdminsPageProps) -> Html {
    let state = use_admin_page_logic(props.current_realm_id);
    let admin_to_delete = use_state(|| None::<Admin>);
    let show_invite_modal = use_state(|| false);
    let current_realm_id = props.current_realm_id;

    let on_close_all = {
        let admin_to_delete = admin_to_delete.clone();
        let show_invite_modal = show_invite_modal.clone();
        let refresh = state.refresh.clone();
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

    let on_request_delete = {
        let admins = state.admins.clone();
        let admin_to_delete = admin_to_delete.clone();
        Callback::from(move |admin_row: AdminRowProps| {
            if let Some(found) = admins.iter().find(|a| a.id == admin_row.id) {
                admin_to_delete.set(Some(found.clone()));
            }
        })
    };

    let on_confirm_delete = {
        let admin_to_delete = admin_to_delete.clone();
        let on_close_all = on_close_all.clone();
        let realm_id = props.current_realm_id;

        Callback::from(move |_: MouseEvent| {
            if let Some(admin) = (*admin_to_delete).clone() {
                let admin_id = admin.id;
                let on_close_all = on_close_all.clone();

                wasm_bindgen_futures::spawn_local(async move {
                    admin_service::delete(realm_id, admin_id).await;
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
                    class="bg-blue-600 hover:bg-blue-500 text-white font-bold py-3 px-6 rounded-xl shadow-lg shadow-blue-900/40 transition-all active:scale-95 flex items-center gap-2"
                >
                    <span>{"+"}</span>
                    <span>{"Invite Admin"}</span>
                </button>
            </div>

            <AdminTable
                admins={state.admins.clone()}
                loading={state.loading}
                current_admin_id={props.current_admin_id}
                on_delete={on_request_delete}
            />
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
