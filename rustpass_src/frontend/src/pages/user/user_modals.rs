use crate::components::forms::user::user_details_modal::UserDetailsModal;
use crate::components::modal::ModalSize;
use crate::components::{DeleteConfirm, Modal, UserForm, UserInviteForm};
use crate::models::user::UpdateUserDto;
use crate::pages::user::hooks::UserModal;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct UserModalsProps {
    pub realm_id: Uuid,
    pub admin_id: Uuid,
    pub active_modal: UserModal,
    pub on_close: Callback<()>,
    pub on_delete: Callback<Uuid>,
    pub on_update: Callback<(Uuid, UpdateUserDto)>,
}

#[component]
pub fn UserModals(props: &UserModalsProps) -> Html {
    let on_close = props.on_close.clone();
    let on_close_click = Callback::from(move |_: MouseEvent| on_close.emit(()));

    match &props.active_modal {
        UserModal::None => html! {},

        UserModal::Invite => html! {
            <Modal title="Invite New Identity" on_close={on_close_click}>
                <UserInviteForm
                    realm_id={props.realm_id}
                    admin_id={props.admin_id}
                    on_success={props.on_close.clone()}
                />
            </Modal>
        },

        UserModal::Edit(user) => {
            let user_id = user.id;
            let on_update = props.on_update.clone();
            let on_close = props.on_close.clone();

            let on_submit = Callback::from(move |(new_first, new_last): (String, String)| {
                let payload = UpdateUserDto {
                    first_name: new_first,
                    last_name: new_last,
                };
                on_update.emit((user_id, payload));
                on_close.emit(());
            });

            html! {
                <Modal title="Edit Identity" on_close={on_close_click.clone()}>
                    <UserForm user={user.clone()} on_submit={on_submit} on_cancel={on_close_click} />
                </Modal>
            }
        }

        UserModal::Delete(user) => {
            let user_id = user.id;
            let on_delete = props.on_delete.clone();
            let on_close = props.on_close.clone();

            let on_confirm = Callback::from(move |_: MouseEvent| {
                on_delete.emit(user_id);
                on_close.emit(());
            });

            html! {
                <Modal title="Confirm Deletion" on_close={on_close_click.clone()}>
                    <DeleteConfirm
                        name={user.email.clone()}
                        entity_type="User"
                        on_cancel={on_close_click}
                        {on_confirm}
                    />
                </Modal>
            }
        }

        UserModal::View(user) => html! {
            <Modal title="User Details" size={ModalSize::Large} on_close={on_close_click.clone()}>
                <UserDetailsModal
                    realm_id={props.realm_id}
                    user_id={user.id}
                    user_name={user.email.clone()}
                    on_close={on_close_click}
                />
            </Modal>
        },
    }
}
