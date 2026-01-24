use crate::models::client::RedirectUrl;
use uuid::Uuid;
use yew::{Callback, Html, Properties, component, html};

#[derive(Properties, PartialEq)]
pub struct RedirectUrlsTabProps {
    pub urls: Vec<RedirectUrl>,
    pub on_add: Callback<()>,
    pub on_delete_request: Callback<Uuid>,
}

#[component]
pub fn RedirectUrlsTab(props: &RedirectUrlsTabProps) -> Html {
    html! {
        <div>
            <div class="mb-4 flex justify-between items-start">
                <p class="text-sm text-gray-500">
                    {"Authorized redirect URIs for OAuth2/OIDC flows. These are the endpoints where users will be redirected after authentication."}
                </p>
                <button
                    onclick={let cb = props.on_add.clone(); move |_| cb.emit(())}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-4 py-2 rounded-lg font-bold text-xs transition-all shadow-lg shadow-blue-900/20 active:scale-95 whitespace-nowrap ml-4"
                >
                    {"+ Add URL"}
                </button>
            </div>

            {
                if props.urls.is_empty() {
                    html! {
                        <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-8 text-center">
                            <p class="text-gray-500">{"No redirect URLs configured for this client."}</p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="space-y-2 max-h-[450px] overflow-y-auto pr-2">
                            { for props.urls.iter().map(|url| {
                                let url_id = url.id;
                                html! {
                                    <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4 hover:bg-gray-900/50 transition-colors group">
                                        <div class="flex items-start gap-3">
                                            <span class="text-blue-500 font-bold text-xs mt-0.5 flex-shrink-0">{"↪"}</span>
                                            <code class="text-sm font-mono text-gray-300 flex-1 break-all">{&url.url}</code>
                                            <button
                                                onclick={let cb = props.on_delete_request.clone(); move |_| cb.emit(url_id)}
                                                class="opacity-0 group-hover:opacity-100 text-red-500 hover:text-red-400 transition-all px-2 py-1 text-xs font-bold flex-shrink-0"
                                                title="Delete"
                                            >
                                                {"✕"}
                                            </button>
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
