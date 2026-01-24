use crate::models::permission_with_assignment::PermissionWithAssignment;
use crate::pages::user::hooks::{group_permissions, use_permission_actions};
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
    let (toggling_id, toggle_action) = use_permission_actions(
        props.realm_id,
        props.user_id,
        props.on_permission_toggle.clone(),
    );

    let groups = group_permissions(&props.permissions);

    html! {
        <div class="space-y-4">
            <div class="max-h-[450px] overflow-y-auto pr-2 space-y-4">
                { for groups.into_iter().map(|group| html! {
                    <div class="bg-gray-900/20 border border-gray-800 rounded-lg p-4">
                        <h3 class="text-sm font-bold text-gray-300 mb-3 pb-2 border-b border-gray-800">
                            {group.client_name}
                        </h3>
                        <div class="space-y-2">
                            { for group.perms.into_iter().map(|perm| html! {
                                <PermissionItem
                                    perm={perm.clone()}
                                    is_toggling={toggling_id == Some(perm.id)}
                                    on_toggle={toggle_action.clone()}
                                />
                            })}
                        </div>
                    </div>
                })}
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ItemProps {
    perm: PermissionWithAssignment,
    is_toggling: bool,
    on_toggle: Callback<(Uuid, bool)>,
}

#[component]
fn PermissionItem(props: &ItemProps) -> Html {
    let is_assigned = props.perm.assigned_user_id.is_some();
    let perm_id = props.perm.id;
    let on_toggle = props.on_toggle.clone();

    html! {
        <div class="flex items-start gap-3 p-3 bg-gray-900/30 border border-gray-800 rounded-lg">
            <div class="flex-1">
                <code class="text-sm font-mono text-gray-300 font-bold">{&props.perm.name}</code>
                <p class="text-xs text-gray-500">{&props.perm.description}</p>
            </div>
            <label class="relative inline-flex items-center cursor-pointer">
                <input
                    type="checkbox"
                    checked={is_assigned}
                    disabled={props.is_toggling}
                    onchange={move |_| on_toggle.emit((perm_id, is_assigned))}
                    class="sr-only peer"
                />
                <div class="w-11 h-6 bg-gray-700 peer-checked:bg-blue-600 rounded-full transition-all
                            after:content-[''] after:absolute after:top-[2px] after:left-[2px]
                            after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all
                            peer-checked:after:translate-x-full">
                </div>
            </label>
        </div>
    }
}
