use crate::models::user::User;
use crate::pages::user::user_row::{UserRow, UserRowProps};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct UserTableProps {
    pub loading: bool,
    pub users: Vec<User>,
    pub on_view: Callback<UserRowProps>,
    pub on_edit: Callback<UserRowProps>,
    pub on_delete: Callback<UserRowProps>,
}

#[component]
pub fn UserTable(props: &UserTableProps) -> Html {
    html! {
        <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
            <table class="w-full text-left border-collapse">
                <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                    <tr>
                        <th class="px-6 py-5">{"Email Address"}</th>
                        <th class="px-6 py-5">{"First Name"}</th>
                        <th class="px-6 py-5">{"Last Name"}</th>
                        <th class="px-6 py-5 text-right">{"Operations"}</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-gray-800/50">
                    {
                        if props.loading {
                            html! { <tr><td colspan="5" class="px-6 py-8 text-center text-gray-500">{"Loading user..."}</td></tr> }
                        } else if props.users.is_empty() {
                            html! { <tr><td colspan="5" class="px-6 py-8 text-center text-gray-500">{"No user found."}</td></tr> }
                        } else {
                            html! {
                                <>
                                    { for props.users.iter().map(|user| {
                                        html! {
                                            <UserRow
                                                key={user.id.to_string()}
                                                id={user.id}
                                                email={user.email.clone()}
                                                first={user.first_name.clone()}
                                                last={user.last_name.clone()}
                                                on_view={props.on_view.clone()}
                                                on_edit={props.on_edit.clone()}
                                                on_delete={props.on_delete.clone()}
                                            />
                                        }
                                    })}
                                </>
                            }
                        }
                    }
                </tbody>
            </table>
        </div>
    }
}
