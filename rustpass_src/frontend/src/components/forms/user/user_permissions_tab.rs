use crate::models::permission_with_assignment::PermissionWithAssignment;
use crate::utils::api::{api_delete, api_post};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Serialize, Deserialize)]
struct AssignPermissionDto {
    permission_id: Uuid,
}

#[derive(Properties, PartialEq)]
pub struct UserPermissionsTabProps {
    pub realm_id: Uuid,
    pub user_id: Uuid,
    pub permissions: Vec<PermissionWithAssignment>,
    pub on_permission_toggle: Callback<Uuid>,
}

#[component]
pub fn UserPermissionsTab(props: &UserPermissionsTabProps) -> Html {
    let toggling = use_state(|| None::<Uuid>);

    let handle_toggle = {
        let realm_id = props.realm_id;
        let user_id = props.user_id;
        let on_permission_toggle = props.on_permission_toggle.clone();
        let toggling = toggling.clone();

        Callback::from(
            move |(permission_id, is_currently_assigned): (Uuid, bool)| {
                let on_permission_toggle = on_permission_toggle.clone();
                let toggling = toggling.clone();

                toggling.set(Some(permission_id));

                wasm_bindgen_futures::spawn_local(async move {
                    let success = if is_currently_assigned {
                        let path = format!(
                            "/realm/{}/user/{}/permission/{}",
                            realm_id, user_id, permission_id
                        );
                        api_delete(&path).await.is_ok()
                    } else {
                        let path = format!("/realm/{}/user/{}/permission", realm_id, user_id);
                        api_post(&path, &AssignPermissionDto { permission_id })
                            .await
                            .is_ok()
                    };

                    if success {
                        on_permission_toggle.emit(permission_id);
                    }
                    toggling.set(None);
                });
            },
        )
    };

    // Group permissions by client
    let grouped_permissions = {
        let mut groups: std::collections::HashMap<String, Vec<&PermissionWithAssignment>> =
            std::collections::HashMap::new();

        for perm in &props.permissions {
            groups
                .entry(perm.client_name.clone())
                .or_insert_with(Vec::new)
                .push(perm);
        }

        let mut sorted: Vec<_> = groups.into_iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        sorted
    };

    html! {
        <div class="space-y-4">
            <div class="mb-4">
                <p class="text-sm text-gray-500">
                    {"Manage permissions for this user. Toggle permissions to grant or revoke access to specific client capabilities."}
                </p>
            </div>

            <div class="max-h-[450px] overflow-y-auto pr-2 space-y-4">
                {
                    if props.permissions.is_empty() {
                        html! {
                            <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-8 text-center">
                                <p class="text-gray-500">{"No permissions available in this realm."}</p>
                            </div>
                        }
                    } else {
                        html! {
                            <>
                                { for grouped_permissions.iter().map(|(client_name, perms)| {
                                    html! {
                                        <div class="bg-gray-900/20 border border-gray-800 rounded-lg p-4">
                                            <div class="mb-3 pb-2 border-b border-gray-800">
                                                <h3 class="text-sm font-bold text-gray-300">{client_name}</h3>
                                                {
                                                    if let Some(desc) = perms.first().and_then(|p| p.client_description.as_ref()) {
                                                        html! { <p class="text-xs text-gray-500 mt-1">{desc}</p> }
                                                    } else {
                                                        html! {}
                                                    }
                                                }
                                            </div>
                                            <div class="space-y-2">
                                                { for perms.iter().map(|perm| {
                                                    let is_assigned = perm.assigned_user_id.is_some();
                                                    let is_toggling = *toggling == Some(perm.id);
                                                    let perm_id = perm.id;

                                                    html! {
                                                        <div class="flex items-start gap-3 p-3 bg-gray-900/30 border border-gray-800 rounded-lg hover:bg-gray-900/50 transition-colors">
                                                            <div class="flex-1">
                                                                <div class="flex items-center gap-2 mb-1">
                                                                    <code class="text-sm font-mono text-gray-300 font-bold">{&perm.name}</code>
                                                                    <span class="text-xs text-gray-600">{"•"}</span>
                                                                    <span class="text-xs font-medium text-gray-500">{&perm.client_name}</span>
                                                                </div>
                                                                <p class="text-xs text-gray-500">{&perm.description}</p>
                                                            </div>
                                                            <label class="relative inline-flex items-center cursor-pointer">
                                                                <input
                                                                    type="checkbox"
                                                                    checked={is_assigned}
                                                                    disabled={is_toggling}
                                                                    onchange={
                                                                        let cb = handle_toggle.clone();
                                                                        move |_| cb.emit((perm_id, is_assigned))
                                                                    }                                                                    class="sr-only peer"
                                                                />
                                                                <div class="w-11 h-6 bg-gray-700 peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-purple-500 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
                                                            </label>
                                                        </div>
                                                    }
                                                })}
                                            </div>
                                        </div>
                                    }
                                })}
                            </>
                        }
                    }
                }
            </div>
        </div>
    }
}
