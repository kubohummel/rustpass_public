pub mod hooks;
mod user_modals;
mod user_row;
mod user_table;

pub use user_row::UserRowProps;

use crate::pages::user::hooks::{UserModal, use_user_details_logic, use_users_page_logic};
use crate::pages::user::user_modals::UserModals;
use crate::pages::user::user_table::UserTable;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct UsersPageProps {
    pub admin_id: Uuid,
    pub realm_id: Uuid,
}

#[component]
pub fn UsersPage(props: &UsersPageProps) -> Html {
    let state = use_users_page_logic(props.realm_id);

    let on_close = {
        let modal = state.active_modal.clone();
        let refresh = state.refresh.clone();
        Callback::from(move |_: ()| {
            modal.set(UserModal::None);
            refresh.emit(());
        })
    };

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"User Management"}</h2>
                    <p class="text-gray-500 text-sm">{"End users within the current realm."}</p>
                </div>
                <button
                    onclick={let m = state.active_modal.clone(); move |_| m.set(UserModal::Invite)}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold shadow-lg active:scale-95 transition-all"
                >
                    {"Invite New User"}
                </button>
            </div>

            <UserTable
                loading={state.loading}
                users={state.users}
                on_view={let m = state.active_modal.clone(); Callback::from(move |u| m.set(UserModal::View(u)))}
                on_edit={let m = state.active_modal.clone(); Callback::from(move |u| m.set(UserModal::Edit(u)))}
                on_delete={let m = state.active_modal.clone(); Callback::from(move |u| m.set(UserModal::Delete(u)))}
            />

            <UserModals
                realm_id={props.realm_id}
                admin_id={props.admin_id}
                active_modal={(*state.active_modal).clone()}
                on_close={on_close}
                on_delete={state.on_delete}
                on_update={state.on_update}
            />
        </div>
    }
}
