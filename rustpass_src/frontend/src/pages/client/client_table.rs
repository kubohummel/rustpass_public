use crate::models::client::Client;
use crate::pages::client::client_row::{ClientRow, ClientRowProps};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ClientTableProps {
    pub clients: Vec<Client>,
    pub loading: bool,
    pub on_view: Callback<ClientRowProps>,
    pub on_edit: Callback<ClientRowProps>,
    pub on_delete: Callback<ClientRowProps>,
}

#[component]
pub fn ClientTable(props: &ClientTableProps) -> Html {
    html! {
        <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
            <table class="w-full text-left border-collapse">
                <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                    <tr>
                        <th class="px-6 py-5">{"Client Name"}</th>
                        <th class="px-6 py-5">{"Description"}</th>
                        <th class="px-6 py-5">{"Created At"}</th>
                        <th class="px-6 py-5 text-right">{"Operations"}</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-gray-800/50">
                    {
                        if props.loading {
                            html! {
                                <tr>
                                    <td colspan="4" class="px-6 py-12 text-center">
                                        <div class="flex flex-col items-center gap-3">
                                            <div class="w-6 h-6 border-2 border-blue-500 border-t-transparent rounded-full animate-spin"></div>
                                            <span class="text-gray-500 font-mono text-xs uppercase tracking-widest">{"Fetching data..."}</span>
                                        </div>
                                    </td>
                                </tr>
                            }
                        } else if props.clients.is_empty() {
                            html! {
                                <tr>
                                    <td colspan="4" class="px-6 py-12 text-center">
                                        <div class="text-gray-600 italic">{"No clients configured in this realm."}</div>
                                    </td>
                                </tr>
                            }
                        } else {
                            html! {
                                { for props.clients.iter().map(|client| {
                                    html! {
                                        <ClientRow
                                            key={client.id.to_string()}
                                            id={client.id}
                                            name={client.name.clone()}
                                            description={client.description.clone()}
                                            created_at={client.created_at.clone()}
                                            on_view={props.on_view.clone()}
                                            on_edit={props.on_edit.clone()}
                                            on_delete={props.on_delete.clone()}
                                        />
                                    }
                                })}
                            }
                        }
                    }
                </tbody>
            </table>
        </div>
    }
}
