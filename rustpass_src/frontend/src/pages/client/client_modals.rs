use super::hooks::ClientModal;
use crate::components::forms::client::client_details_modal::ClientDetailsModal;
use crate::components::forms::client::client_form::ClientForm;
use crate::components::modal::ModalSize;
use crate::components::{DeleteConfirm, Modal};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ClientModalsProps {
    pub realm_id: Uuid,
    pub active_modal: ClientModal,
    pub on_close: Callback<()>,
    pub on_delete: Callback<Uuid>,
}

#[component]
pub fn ClientModals(props: &ClientModalsProps) -> Html {
    let on_close_click = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    match &props.active_modal {
        ClientModal::None => html! {},
        ClientModal::Create => html! {
            <Modal title="Register Application" on_close={on_close_click.clone()}>
                <ClientForm realm_id={props.realm_id} on_success={props.on_close.clone()} on_cancel={on_close_click} />
            </Modal>
        },
        ClientModal::Edit(row) => html! {
            <Modal title="Edit Client" on_close={on_close_click.clone()}>
                <ClientForm
                    realm_id={props.realm_id} client_id={Some(row.id)}
                    initial_name={Some(row.name.clone())} initial_description={Some(row.description.clone())}
                    on_success={props.on_close.clone()} on_cancel={on_close_click}
                />
            </Modal>
        },
        ClientModal::Delete(row) => {
            let id = row.id;
            let on_delete = props.on_delete.clone();
            html! {
                <Modal title="Confirm Deletion" on_close={on_close_click.clone()}>
                    <DeleteConfirm
                        name={row.name.clone()} entity_type="Client"
                        on_cancel={on_close_click} on_confirm={Callback::from(move |_| on_delete.emit(id))}
                    />
                </Modal>
            }
        }
        ClientModal::View(row) => html! {
            <Modal title="Client Details" size={ModalSize::Large} on_close={on_close_click.clone()}>
                <ClientDetailsModal
                    realm_id={props.realm_id}
                    client_id={row.id}
                    client_name={row.name.clone()}
                    on_close={on_close_click}
                />
            </Modal>
        },
    }
}
