pub mod client_details_modals;
mod client_modals;
mod client_row;
mod client_table;
pub mod hooks;

use crate::pages::client::client_modals::ClientModals;
use client_table::ClientTable;
use hooks::{ClientModal, use_clients_page_logic};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ClientsPageProps {
    pub realm_id: Uuid,
}

#[component]
pub fn ClientsPage(props: &ClientsPageProps) -> Html {
    let state = use_clients_page_logic(props.realm_id);

    let on_close = {
        let modal = state.active_modal.clone();
        let refresh = state.refresh.clone();
        Callback::from(move |_: ()| {
            modal.set(ClientModal::None);
            refresh.emit(());
        })
    };

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"Client Applications"}</h2>
                    <p class="text-gray-500 text-sm">{"Registered OIDC/OAuth2 clients."}</p>
                </div>
                <button
                    onclick={let m = state.active_modal.clone(); move |_| m.set(ClientModal::Create)}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold shadow-lg transition-all active:scale-95"
                >
                    {"Register New Client"}
                </button>
            </div>

            <ClientTable
                loading={state.loading}
                clients={state.clients}
                on_view={let m = state.active_modal.clone(); Callback::from(move |c| m.set(ClientModal::View(c)))}
                on_edit={let m = state.active_modal.clone(); Callback::from(move |c| m.set(ClientModal::Edit(c)))}
                on_delete={let m = state.active_modal.clone(); Callback::from(move |c| m.set(ClientModal::Delete(c)))}
            />

            <ClientModals
                realm_id={props.realm_id}
                active_modal={(*state.active_modal).clone()}
                on_close={on_close}
                on_delete={state.on_delete}
            />
        </div>
    }
}
