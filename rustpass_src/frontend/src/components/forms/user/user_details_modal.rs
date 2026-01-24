use crate::components::forms::user::user_info_tab::UserInfoTab;
use crate::components::forms::user::user_permissions_tab::UserPermissionsTab;
use crate::pages::user::hooks::use_user_details_logic;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct UserDetailsModalProps {
    pub realm_id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    pub on_close: Callback<MouseEvent>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum UserDetailTab {
    Info,
    Permissions,
}
#[component]
pub fn UserDetailsModal(props: &UserDetailsModalProps) -> Html {
    let state = use_user_details_logic(props.realm_id, props.user_id);

    let tab_class = |tab: UserDetailTab| {
        let base = "px-8 py-4 font-black text-[11px] tracking-[0.2em] border-b-2 transition-all duration-300 uppercase";
        if *state.active_tab == tab {
            format!("{} border-blue-500 text-blue-400 bg-blue-500/5", base)
        } else {
            format!(
                "{} border-transparent text-gray-500 hover:text-gray-300 hover:bg-gray-800/30 cursor-pointer",
                base
            )
        }
    };

    html! {
       <div class="flex flex-col space-y-8">
            <div class="flex border-b border-gray-800 bg-gray-900/20 rounded-t-xl overflow-hidden">
                <button
                    onclick={let s = state.active_tab.clone(); move |_| s.set(UserDetailTab::Info)}
                    class={tab_class(UserDetailTab::Info)}
                >
                    {"General"}
                </button>
                <button
                    onclick={let s = state.active_tab.clone(); move |_| s.set(UserDetailTab::Permissions)}
                    class={tab_class(UserDetailTab::Permissions)}
                >
                    {"Permissions"}
                </button>
            </div>

            <div class="min-h-[400px]">
                {
                    if state.loading {
                        html! {
                            <div class="flex items-center justify-center h-[400px] animate-pulse text-gray-600 font-mono">
                                {"// SYNCING_USER_DATA..."}
                            </div>
                        }
                    } else {
                        match *state.active_tab {
                            UserDetailTab::Info => html! { <UserInfoTab user={state.user.clone()} /> },
                            UserDetailTab::Permissions => html! {
                                <UserPermissionsTab
                                    realm_id={props.realm_id}
                                    user_id={props.user_id}
                                    permissions={state.permissions.clone()}
                                    on_permission_toggle={
                                        let r = state.refresh_permissions.clone();
                                        Callback::from(move |_| r.emit(()))
                                    }
                                />
                            },
                        }
                    }
                }
            </div>
        </div>
    }
}
