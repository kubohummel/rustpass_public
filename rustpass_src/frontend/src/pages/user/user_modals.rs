use yew::prelude::*;
use uuid::Uuid;
use crate::components::{Modal, UserForm, UserInviteForm, DeleteConfirm};
use crate::components::modal::ModalSize;
use crate::components::forms::user::user_details_modal::UserDetailsModal;
use crate::pages::user::UserRowProps;
use crate::utils::api::api_put;

#[derive(Properties, PartialEq)]
pub struct UserModalsProps {
    pub realm_id: Uuid,
    pub admin_id: Uuid,
    pub is_invite_open: bool,
    pub user_to_edit: Option<UserRowProps>,
    pub user_to_delete: Option<UserRowProps>,
    pub user_to_view: Option<UserRowProps>,
    pub on_close: Callback<()>,
}

#[component]
pub fn UserModals(props: &UserModalsProps) -> Html {
    let on_close_click = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    let on_submit_update = {
        let user_to_edit = props.user_to_edit.clone();
        let realm_id = props.realm_id;
        let on_success = props.on_close.clone();

        Callback::from(move |_: MouseEvent| {
            if let Some(user) = user_to_edit.clone() {
                let on_success = on_success.clone();
                let path = format!("/realm/{}/user/{}", realm_id, user.id);

                // TODO
                let body = serde_json::json!({
                    "first_name": user.first,
                    "last_name": user.last
                });

                wasm_bindgen_futures::spawn_local(async move {
                    if api_put(&path, &body).await.is_ok() {
                        on_success.emit(());
                    }
                });
            }
        })
    };

    let on_confirm_delete = {
        let user_to_delete = props.user_to_delete.clone();
        let realm_id = props.realm_id;
        let on_success = props.on_close.clone();

        Callback::from(move |_: MouseEvent| {
            if let Some(user) = user_to_delete.clone() {
                let on_success = on_success.clone();
                let path = format!("/realm/{}/user/{}", realm_id, user.id);

                wasm_bindgen_futures::spawn_local(async move {
                    if crate::utils::api::api_delete(&path).await.is_ok() {
                        on_success.emit(());
                    }
                });
            }
        })
    };

    html! {
        <>
            if props.is_invite_open {
                <Modal title="Invite New Identity" on_close={on_close_click.clone()}>
                    <UserInviteForm
                        realm_id={props.realm_id}
                        admin_id={props.admin_id}
                        on_success={props.on_close.clone()}
                    />
                </Modal>
            }
            if let Some(user) = &props.user_to_edit {
                <Modal title="Edit Identity" on_close={on_close_click.clone()}>
                    <UserForm
                        user={user.clone()}
                        on_submit={on_submit_update}
                        on_cancel={on_close_click.clone()}
                    />
            </Modal>
            }
            if let Some(user) = &props.user_to_delete {
                <Modal title="Confirm Deletion" on_close={on_close_click.clone()}>
                    <DeleteConfirm
                        name={user.email.clone()}
                        entity_type="User"
                        on_cancel={on_close_click.clone()}
                        on_confirm={on_confirm_delete}
                    />
                </Modal>
            }
            if let Some(user) = &props.user_to_view {
                <Modal title="User Details" size={ModalSize::Large} on_close={on_close_click.clone()}>
                    <UserDetailsModal
                        realm_id={props.realm_id}
                        user_id={user.id} user_name={user.email.clone()}
                        on_close={on_close_click.clone()}
                    />
                </Modal>
            }
        </>
    }
}