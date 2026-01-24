use crate::models::client::Client;
use yew::{Html, Properties, component, html};

#[derive(Properties, PartialEq)]
pub struct InfoTabProps {
    pub client: Option<Client>,
}

#[component]
pub fn InfoTab(props: &InfoTabProps) -> Html {
    if let Some(client) = &props.client {
        html! {
            <div class="space-y-4">
                <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4">
                    <label class="block text-[10px] uppercase tracking-widest font-black text-gray-500 mb-2">
                        {"Client ID"}
                    </label>
                    <code class="block text-sm font-mono text-blue-400 bg-blue-900/10 px-3 py-2 rounded break-all">
                        {client.id.to_string()}
                    </code>
                </div>

                <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4">
                    <label class="block text-[10px] uppercase tracking-widest font-black text-gray-500 mb-2">
                        {"Name"}
                    </label>
                    <p class="text-sm text-gray-300 break-words">{&client.name}</p>
                </div>

                <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4">
                    <label class="block text-[10px] uppercase tracking-widest font-black text-gray-500 mb-2">
                        {"Description"}
                    </label>
                    <p class="text-sm text-gray-400 italic break-words">{&client.description}</p>
                </div>

                <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4">
                    <label class="block text-[10px] uppercase tracking-widest font-black text-gray-500 mb-2">
                        {"Realm ID"}
                    </label>
                    <code class="block text-sm font-mono text-gray-400 bg-gray-900/10 px-3 py-2 rounded break-all">
                        {client.realm_id.to_string()}
                    </code>
                </div>

                <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4">
                    <label class="block text-[10px] uppercase tracking-widest font-black text-gray-500 mb-2">
                        {"Created At"}
                    </label>
                    <p class="text-sm text-gray-400 font-mono">{&client.created_at}</p>
                </div>
            </div>
        }
    } else {
        html! {
            <div class="flex items-center justify-center h-[400px]">
                <p class="text-gray-500">{"No client details available."}</p>
            </div>
        }
    }
}
