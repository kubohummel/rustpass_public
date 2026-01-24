use crate::models::permission::Permission;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PermissionsTabProps {
    pub permissions: Vec<Permission>,
    pub on_add: Callback<()>,
    pub on_delete_request: Callback<Uuid>,
}

#[component]
pub fn PermissionsTab(props: &PermissionsTabProps) -> Html {
    html! {
        <div>
            <div class="mb-4 flex justify-between items-start">
                <p class="text-sm text-gray-500">
                    {"Permissions define what resources and actions this client can access. Each permission represents a specific capability or scope that can be granted to users."}
                </p>
                <button
                    onclick={let cb = props.on_add.clone(); move |_| cb.emit(())}
                    class="bg-purple-600 hover:bg-purple-500 text-white px-4 py-2 rounded-lg font-bold text-xs transition-all shadow-lg shadow-purple-900/20 active:scale-95 whitespace-nowrap ml-4"
                >
                    {"+ Add Permission"}
                </button>
            </div>

            {
                if props.permissions.is_empty() {
                    html! {
                        <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-8 text-center">
                            <p class="text-gray-500">{"No permissions configured for this client."}</p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="space-y-2">
                            { for props.permissions.iter().map(|permission| {
                                let permission_id = permission.id;
                                html! {
                                    <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4 hover:bg-gray-900/50 transition-colors group">
                                        <div class="flex items-start gap-3">
                                            <span class="text-purple-500 font-bold text-xs mt-0.5 flex-shrink-0">{"🔐"}</span>
                                            <div class="flex-1">
                                                <div class="flex items-start justify-between gap-3">
                                                    <div class="flex-1">
                                                        <code class="text-sm font-mono text-gray-300 font-bold">{&permission.name}</code>
                                                        <p class="text-xs text-gray-500 mt-1">{&permission.description}</p>
                                                    </div>
                                                    <button
                                                        onclick={let cb = props.on_delete_request.clone(); move |_| cb.emit(permission_id)}
                                                        class="opacity-0 group-hover:opacity-100 text-red-500 hover:text-red-400 transition-all px-2 py-1 text-xs font-bold flex-shrink-0"
                                                        title="Delete"
                                                    >
                                                        {"✕"}
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    }
                }
            }
        </div>
    }
}
