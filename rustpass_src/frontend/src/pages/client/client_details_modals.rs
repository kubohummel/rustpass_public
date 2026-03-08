use crate::components::forms::client::{
    permission_create_form_v2::PermissionCreateFormV2, url_form::UrlForm,
};
use crate::components::{DeleteConfirm, Modal};
use crate::models::client::UrlType;
use crate::pages::client::hooks::ClientDetailModal;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ClientDetailsModalsProps {
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub active_modal: ClientDetailModal,
    pub on_close: Callback<()>,
    pub on_delete_url: Callback<(Uuid, UrlType)>,
    pub on_delete_perm: Callback<Uuid>,
}

#[component]
pub fn ClientDetailsModals(props: &ClientDetailsModalsProps) -> Html {
    let on_close_click = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    match &props.active_modal {
        ClientDetailModal::None => html! {},

        ClientDetailModal::AddUrl(u_type) => html! {
            <Modal title={format!("Add {}", u_type.label())} on_close={on_close_click.clone()}>
                <UrlForm
                    realm_id={props.realm_id}
                    client_id={props.client_id}
                    url_type={*u_type}
                    on_success={props.on_close.clone()}
                    on_cancel={on_close_click}
                />
            </Modal>
        },

        ClientDetailModal::DeleteUrl(id, u_type) => {
            let (id, u_type) = (*id, *u_type);
            let on_delete = props.on_delete_url.clone();
            let on_close = props.on_close.clone();
            html! {
                <Modal title="Confirm Delete" on_close={on_close_click.clone()}>
                    <DeleteConfirm
                        name={format!("{}", id)}
                        entity_type={u_type.label().to_string()}
                        on_cancel={on_close_click}
                        on_confirm={Callback::from(move |_| {
                            on_delete.emit((id, u_type));
                            on_close.emit(());
                        })}
                    />
                </Modal>
            }
        }

        ClientDetailModal::AddPermission => html! {
            <Modal title="Add Permission" on_close={on_close_click.clone()}>
                <PermissionCreateFormV2
                    realm_id={props.realm_id}
                    client_id={props.client_id}
                    on_success={props.on_close.clone()}
                    on_cancel={on_close_click}
                />
            </Modal>
        },

        ClientDetailModal::DeletePermission(id) => {
            let id = *id;
            let on_delete = props.on_delete_perm.clone();
            html! {
                <Modal title="Confirm Delete" on_close={on_close_click.clone()}>
                    <DeleteConfirm
                        name={format!("{}", id)}
                        entity_type="Permission"
                        on_cancel={on_close_click}
                        on_confirm={Callback::from(move |_| on_delete.emit(id))}
                    />
                </Modal>
            }
        }
    }
}
