use crate::models::user::User;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct UserInfoTabProps {
    pub user: Option<User>,
}

#[component]
pub fn UserInfoTab(props: &UserInfoTabProps) -> Html {
    html! {
        <div class="space-y-6">
            {
                if let Some(user) = &props.user {
                    html! {
                        <div class="space-y-4">
                            <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-5">
                                <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-2">
                                    {"Email Address"}
                                </label>
                                <code class="text-gray-300 font-mono text-sm">{&user.email}</code>
                            </div>

                            <div class="grid grid-cols-2 gap-4">
                                <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-5">
                                    <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-2">
                                        {"First Name"}
                                    </label>
                                    <p class="text-gray-300 font-medium">{&user.first_name}</p>
                                </div>

                                <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-5">
                                    <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-2">
                                        {"Last Name"}
                                    </label>
                                    <p class="text-gray-300 font-medium">{&user.last_name}</p>
                                </div>
                            </div>

                            <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-5">
                                <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-2">
                                    {"User ID"}
                                </label>
                                <code class="text-gray-500 font-mono text-xs">{user.id.to_string()}</code>
                            </div>

                            <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-5">
                                <label class="block text-xs font-bold text-gray-500 uppercase tracking-wider mb-2">
                                    {"Realm ID"}
                                </label>
                                <code class="text-gray-500 font-mono text-xs">{user.realm_id.to_string()}</code>
                            </div>
                        </div>
                    }
                } else {
                    html! {
                        <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-8 text-center">
                            <p class="text-gray-500">{"Loading user information..."}</p>
                        </div>
                    }
                }
            }
        </div>
    }
}
