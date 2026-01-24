use crate::components::forms::user::user_info_tab::UserInfoTab;
use crate::components::forms::user::user_permissions_tab::UserPermissionsTab;
use crate::models::permission_with_assignment::PermissionWithAssignment;
use crate::models::user::User;
use crate::utils::api::api_get;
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
enum DetailTab {
    Info,
    Permissions,
}

#[component]
pub fn UserDetailsModal(props: &UserDetailsModalProps) -> Html {
    let active_tab = use_state(|| DetailTab::Info);
    let user_details = use_state(|| None::<User>);
    let permissions = use_state(Vec::<PermissionWithAssignment>::new);
    let loading = use_state(|| true);

    let realm_id = props.realm_id;
    let user_id = props.user_id;

    // Fetch all data on mount
    {
        let user_details = user_details.clone();
        let permissions = permissions.clone();
        let loading = loading.clone();

        use_effect_with((realm_id, user_id), move |(r_id, u_id)| {
            let r_id = *r_id;
            let u_id = *u_id;
            wasm_bindgen_futures::spawn_local(async move {
                // Fetch user details
                let user_path = format!("/realm/{}/user/{}", r_id, u_id);
                if let Ok(response) = api_get(&user_path).await
                    && let Ok(data) = response.json::<User>().await
                {
                    user_details.set(Some(data));
                }

                // Fetch available permissions with assignment status
                let permissions_path =
                    format!("/realm/{}/user/{}/available-permissions", r_id, u_id);
                if let Ok(response) = api_get(&permissions_path).await
                    && let Ok(data) = response.json::<Vec<PermissionWithAssignment>>().await
                {
                    permissions.set(data);
                }

                loading.set(false);
            });
            || ()
        });
    }

    let refresh_permissions = {
        let permissions = permissions.clone();
        Callback::from(move |_| {
            let permissions = permissions.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let permissions_path =
                    format!("/realm/{}/user/{}/available-permissions", realm_id, user_id);
                if let Ok(response) = api_get(&permissions_path).await
                    && let Ok(data) = response.json::<Vec<PermissionWithAssignment>>().await
                {
                    permissions.set(data);
                }
            });
        })
    };

    let tab_class = |tab: DetailTab| {
        if *active_tab == tab {
            "px-6 py-3 font-bold text-sm border-b-2 border-blue-500 text-blue-400 transition-all"
        } else {
            "px-6 py-3 font-bold text-sm border-b-2 border-transparent text-gray-500 hover:text-gray-300 transition-all cursor-pointer"
        }
    };

    html! {
        <div class="w-full max-w-[1400px]">
            // Tabs navigation
            <div class="flex border-b border-gray-800 mb-6">
                <button
                    onclick={let s = active_tab.clone(); move |_| s.set(DetailTab::Info)}
                    class={tab_class(DetailTab::Info)}
                >
                    {"USER INFO"}
                </button>
                <button
                    onclick={let s = active_tab.clone(); move |_| s.set(DetailTab::Permissions)}
                    class={tab_class(DetailTab::Permissions)}
                >
                    {"PERMISSIONS"}
                </button>
            </div>

            // Tab content
            <div class="min-h-[400px] max-h-[600px] overflow-y-auto">
                {
                    if *loading {
                        html! {
                            <div class="flex items-center justify-center h-[400px]">
                                <p class="text-gray-500">{"Loading user details..."}</p>
                            </div>
                        }
                    } else {
                        match *active_tab {
                            DetailTab::Info => html! { <UserInfoTab user={user_details.as_ref().cloned()} /> },
                            DetailTab::Permissions => html! {
                                <UserPermissionsTab
                                    realm_id={realm_id}
                                    user_id={user_id}
                                    permissions={(*permissions).clone()}
                                    on_permission_toggle={refresh_permissions.clone()}
                                />
                            },
                        }
                    }
                }
            </div>
        </div>
    }
}
