use crate::components::{Modal, OriginUrlForm, RedirectUrlForm};
use crate::utils::api::{api_delete, api_get};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
struct RedirectUrl {
    id: Uuid,
    client_id: Uuid,
    url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
struct OriginUrl {
    id: Uuid,
    client_id: Uuid,
    url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
struct ClientDetails {
    id: Uuid,
    realm_id: Uuid,
    created_at: String,
    name: String,
    description: String,
}

#[derive(Properties, PartialEq)]
pub struct ClientDetailsModalProps {
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub client_name: String,
    pub on_close: Callback<MouseEvent>,
}

#[derive(Clone, Copy, PartialEq)]
enum DetailTab {
    Info,
    RedirectUrls,
    OriginUrls,
}

#[component]
pub fn ClientDetailsModal(props: &ClientDetailsModalProps) -> Html {
    let active_tab = use_state(|| DetailTab::Info);
    let client_details = use_state(|| None::<ClientDetails>);
    let redirect_urls = use_state(Vec::<RedirectUrl>::new);
    let origin_urls = use_state(Vec::<OriginUrl>::new);
    let loading = use_state(|| true);
    let show_add_redirect = use_state(|| false);
    let show_add_origin = use_state(|| false);
    let confirm_delete_redirect = use_state(|| None::<Uuid>);
    let confirm_delete_origin = use_state(|| None::<Uuid>);

    let realm_id = props.realm_id;
    let client_id = props.client_id;

    // Fetch all data on mount
    {
        let client_details = client_details.clone();
        let redirect_urls = redirect_urls.clone();
        let origin_urls = origin_urls.clone();
        let loading = loading.clone();

        use_effect_with((realm_id, client_id), move |(r_id, c_id)| {
            let r_id = *r_id;
            let c_id = *c_id;
            wasm_bindgen_futures::spawn_local(async move {
                // Fetch client details
                let client_path = format!("/realm/{}/client/{}", r_id, c_id);
                if let Ok(response) = api_get(&client_path).await
                    && let Ok(data) = response.json::<ClientDetails>().await
                {
                    client_details.set(Some(data));
                }

                // Fetch redirect URLs
                let redirect_path = format!("/realm/{}/client/{}/redirect_url", r_id, c_id);
                if let Ok(response) = api_get(&redirect_path).await
                    && let Ok(data) = response.json::<Vec<RedirectUrl>>().await
                {
                    redirect_urls.set(data);
                }

                // Fetch origin URLs
                let origin_path = format!("/realm/{}/client/{}/origin_url", r_id, c_id);
                if let Ok(response) = api_get(&origin_path).await
                    && let Ok(data) = response.json::<Vec<OriginUrl>>().await
                {
                    origin_urls.set(data);
                }

                loading.set(false);
            });
            || ()
        });
    }

    let refresh_data = {
        let redirect_urls = redirect_urls.clone();
        let origin_urls = origin_urls.clone();
        Callback::from(move |_| {
            let redirect_urls = redirect_urls.clone();
            let origin_urls = origin_urls.clone();
            wasm_bindgen_futures::spawn_local(async move {
                // Fetch redirect URLs
                let redirect_path =
                    format!("/realm/{}/client/{}/redirect_url", realm_id, client_id);
                if let Ok(response) = api_get(&redirect_path).await
                    && let Ok(data) = response.json::<Vec<RedirectUrl>>().await
                {
                    redirect_urls.set(data);
                }

                // Fetch origin URLs
                let origin_path = format!("/realm/{}/client/{}/origin_url", realm_id, client_id);
                if let Ok(response) = api_get(&origin_path).await
                    && let Ok(data) = response.json::<Vec<OriginUrl>>().await
                {
                    origin_urls.set(data);
                }
            });
        })
    };

    let on_redirect_success = {
        let show_add_redirect = show_add_redirect.clone();
        let refresh = refresh_data.clone();
        Callback::from(move |_| {
            show_add_redirect.set(false);
            refresh.emit(());
        })
    };

    let on_origin_success = {
        let show_add_origin = show_add_origin.clone();
        let refresh = refresh_data.clone();
        Callback::from(move |_| {
            show_add_origin.set(false);
            refresh.emit(());
        })
    };

    let on_close_redirect_modal = {
        let show_add_redirect = show_add_redirect.clone();
        Callback::from(move |_: MouseEvent| show_add_redirect.set(false))
    };

    let on_close_origin_modal = {
        let show_add_origin = show_add_origin.clone();
        Callback::from(move |_: MouseEvent| show_add_origin.set(false))
    };

    let on_delete_redirect = {
        let confirm_delete = confirm_delete_redirect.clone();
        let refresh = refresh_data.clone();
        Callback::from(move |url_id: Uuid| {
            let confirm_delete = confirm_delete.clone();
            let refresh = refresh.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!(
                    "/realm/{}/client/{}/redirect_url/{}",
                    realm_id, client_id, url_id
                );
                if api_delete(&path).await.is_ok() {
                    confirm_delete.set(None);
                    refresh.emit(());
                }
            });
        })
    };

    let on_delete_origin = {
        let confirm_delete = confirm_delete_origin.clone();
        let refresh = refresh_data.clone();
        Callback::from(move |url_id: Uuid| {
            let confirm_delete = confirm_delete.clone();
            let refresh = refresh.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!(
                    "/realm/{}/client/{}/origin_url/{}",
                    realm_id, client_id, url_id
                );
                if api_delete(&path).await.is_ok() {
                    confirm_delete.set(None);
                    refresh.emit(());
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
        <div class="w-full max-w-[1000px]">
            // Tabs navigation
            <div class="flex border-b border-gray-800 mb-6">
                <button
                    onclick={let s = active_tab.clone(); move |_| s.set(DetailTab::Info)}
                    class={tab_class(DetailTab::Info)}
                >
                    {"CLIENT INFO"}
                </button>
                <button
                    onclick={let s = active_tab.clone(); move |_| s.set(DetailTab::RedirectUrls)}
                    class={tab_class(DetailTab::RedirectUrls)}
                >
                    {"REDIRECT URLs"}
                </button>
                <button
                    onclick={let s = active_tab.clone(); move |_| s.set(DetailTab::OriginUrls)}
                    class={tab_class(DetailTab::OriginUrls)}
                >
                    {"ORIGIN URLs"}
                </button>
            </div>

            // Tab content
            <div class="min-h-[400px]">
                {
                    if *loading {
                        html! {
                            <div class="flex items-center justify-center h-[400px]">
                                <p class="text-gray-500">{"Loading client details..."}</p>
                            </div>
                        }
                    } else {
                        match *active_tab {
                            DetailTab::Info => html! { <InfoTab client={client_details.as_ref().cloned()} /> },
                            DetailTab::RedirectUrls => html! {
                                <RedirectUrlsTab
                                    urls={(*redirect_urls).clone()}
                                    on_add={let s = show_add_redirect.clone(); Callback::from(move |_| s.set(true))}
                                    on_delete_request={let s = confirm_delete_redirect.clone(); Callback::from(move |id| s.set(Some(id)))}
                                />
                            },
                            DetailTab::OriginUrls => html! {
                                <OriginUrlsTab
                                    urls={(*origin_urls).clone()}
                                    on_add={let s = show_add_origin.clone(); Callback::from(move |_| s.set(true))}
                                    on_delete_request={let s = confirm_delete_origin.clone(); Callback::from(move |id| s.set(Some(id)))}
                                />
                            },
                        }
                    }
                }
            </div>

            if *show_add_redirect {
                <Modal title="Add Redirect URL" on_close={on_close_redirect_modal.clone()}>
                    <RedirectUrlForm
                        realm_id={realm_id}
                        client_id={client_id}
                        on_success={on_redirect_success.clone()}
                        on_cancel={on_close_redirect_modal.clone()}
                    />
                </Modal>
            }

            if *show_add_origin {
                <Modal title="Add Origin URL" on_close={on_close_origin_modal.clone()}>
                    <OriginUrlForm
                        realm_id={realm_id}
                        client_id={client_id}
                        on_success={on_origin_success.clone()}
                        on_cancel={on_close_origin_modal.clone()}
                    />
                </Modal>
            }

            if let Some(redirect_id) = *confirm_delete_redirect {
                <Modal title="Confirm Delete" on_close={let s = confirm_delete_redirect.clone(); Callback::from(move |_| s.set(None))}>
                    <div class="space-y-4">
                        <p class="text-gray-300">{"Are you sure you want to delete this redirect URL?"}</p>
                        <div class="flex gap-3 justify-end">
                            <button
                                onclick={let s = confirm_delete_redirect.clone(); move |_| s.set(None)}
                                class="px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg font-bold text-xs transition-all"
                            >
                                {"Cancel"}
                            </button>
                            <button
                                onclick={let cb = on_delete_redirect.clone(); move |_| cb.emit(redirect_id)}
                                class="px-4 py-2 bg-red-600 hover:bg-red-500 text-white rounded-lg font-bold text-xs transition-all"
                            >
                                {"Delete"}
                            </button>
                        </div>
                    </div>
                </Modal>
            }

            if let Some(origin_id) = *confirm_delete_origin {
                <Modal title="Confirm Delete" on_close={let s = confirm_delete_origin.clone(); Callback::from(move |_| s.set(None))}>
                    <div class="space-y-4">
                        <p class="text-gray-300">{"Are you sure you want to delete this origin URL?"}</p>
                        <div class="flex gap-3 justify-end">
                            <button
                                onclick={let s = confirm_delete_origin.clone(); move |_| s.set(None)}
                                class="px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg font-bold text-xs transition-all"
                            >
                                {"Cancel"}
                            </button>
                            <button
                                onclick={let cb = on_delete_origin.clone(); move |_| cb.emit(origin_id)}
                                class="px-4 py-2 bg-red-600 hover:bg-red-500 text-white rounded-lg font-bold text-xs transition-all"
                            >
                                {"Delete"}
                            </button>
                        </div>
                    </div>
                </Modal>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct InfoTabProps {
    client: Option<ClientDetails>,
}

#[component]
fn InfoTab(props: &InfoTabProps) -> Html {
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

#[derive(Properties, PartialEq)]
struct RedirectUrlsTabProps {
    urls: Vec<RedirectUrl>,
    on_add: Callback<()>,
    on_delete_request: Callback<Uuid>,
}

#[component]
fn RedirectUrlsTab(props: &RedirectUrlsTabProps) -> Html {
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
                        <div class="space-y-2">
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

#[derive(Properties, PartialEq)]
struct OriginUrlsTabProps {
    urls: Vec<OriginUrl>,
    on_add: Callback<()>,
    on_delete_request: Callback<Uuid>,
}

#[component]
fn OriginUrlsTab(props: &OriginUrlsTabProps) -> Html {
    html! {
        <div>
            <div class="mb-4 flex justify-between items-start">
                <p class="text-sm text-gray-500">
                    {"Allowed CORS origins for this client. These origins are permitted to make cross-origin requests to the authentication endpoints."}
                </p>
                <button
                    onclick={let cb = props.on_add.clone(); move |_| cb.emit(())}
                    class="bg-green-600 hover:bg-green-500 text-white px-4 py-2 rounded-lg font-bold text-xs transition-all shadow-lg shadow-green-900/20 active:scale-95 whitespace-nowrap ml-4"
                >
                    {"+ Add URL"}
                </button>
            </div>

            {
                if props.urls.is_empty() {
                    html! {
                        <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-8 text-center">
                            <p class="text-gray-500">{"No origin URLs configured for this client."}</p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="space-y-2">
                            { for props.urls.iter().map(|url| {
                                let url_id = url.id;
                                html! {
                                    <div class="bg-gray-900/30 border border-gray-800 rounded-lg p-4 hover:bg-gray-900/50 transition-colors group">
                                        <div class="flex items-start gap-3">
                                            <span class="text-green-500 font-bold text-xs mt-0.5 flex-shrink-0">{"⊕"}</span>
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
