use crate::models::admin::Admin;
use crate::pages::admin::admin_row::{AdminRow, AdminRowProps};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct AdminTableProps {
    pub loading: bool,
    pub admins: Vec<Admin>,
    pub current_admin_id: Uuid,
    pub on_delete: Callback<AdminRowProps>,
}

#[component]
pub fn AdminTable(props: &AdminTableProps) -> Html {
    html! {
        <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
            <table class="w-full text-left border-collapse">
                <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                    <tr>
                        <th class="px-6 py-5">{"Email Address"}</th>
                        <th class="px-6 py-5">{"First Name"}</th>
                        <th class="px-6 py-5">{"Last Name"}</th>
                        <th class="px-6 py-5">{"Access Level"}</th>
                        <th class="px-6 py-5 text-right">{"Operations"}</th>
                    </tr>
                </thead>

                <tbody class="divide-y divide-gray-800/50">
                    {
                        if props.loading {
                            html! {
                                <tr>
                                    <td colspan="5" class="px-6 py-8 text-center text-gray-500">
                                        {"Loading administrators..."}
                                    </td>
                                </tr>
                            }
                        } else if props.admins.is_empty() {
                            html! {
                                <tr>
                                    <td colspan="5" class="px-6 py-8 text-center text-gray-500">
                                        {"No administrators found."}
                                    </td>
                                </tr>
                            }
                        } else {
                            html! {
                                <>
                                    { for props.admins.iter().map(|admin| {
                                        html! {
                                            <AdminRow
                                                key={admin.id.to_string()}
                                                id={admin.id}
                                                email={admin.email.clone()}
                                                first={admin.first_name.clone()}
                                                last={admin.last_name.clone()}
                                                role={admin.role.clone()}
                                                current_admin_id={props.current_admin_id}
                                                on_delete={props.on_delete.clone()}
                                            />
                                        }
                                    }) }
                                </>
                            }
                        }
                    }
                </tbody>
            </table>
        </div>
    }
}
