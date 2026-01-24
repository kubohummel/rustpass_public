mod admin_row;
mod admin_table;
mod hooks;

use crate::components::{DeleteConfirm, Modal};
use crate::models::admin::Admin;
use crate::pages::admin::admin_row::{AdminRow, AdminRowProps};
use crate::pages::admin::admin_table::AdminTable;
use crate::pages::admin::hooks::use_admin_page_logic;
use uuid::Uuid;
use web_sys::MouseEvent;
use yew::{Callback, Html, Properties, component, html, use_effect_with, use_state};
use crate::services::admin_service;

#[derive(Properties, PartialEq, Clone)]
pub struct AdminsPageProps {
    pub current_admin_id: Uuid,
    pub current_realm_id: Uuid,
}

#[component]
pub fn AdminsPage(props: &AdminsPageProps) -> Html {
    let state = use_admin_page_logic(props.current_realm_id);
    let admin_to_delete = use_state(|| None::<Admin>);

    let on_close_all = {
        let admin_to_delete = admin_to_delete.clone();
        let refresh = state.refresh.clone();
        Callback::from(move |_: ()| {
            admin_to_delete.set(None);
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

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"Administrator Management"}</h2>
                    <p class="text-gray-500 text-sm">{"System administrators with full access privileges."}</p>
                </div>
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
        </div>
    }
}
