use crate::components::forms::client::info_tab::InfoTab;
use crate::components::forms::client::permissions_tab::PermissionsTab;
use crate::components::forms::client::urls_tab::UrlsTab;
use crate::models::client::UrlType;
use crate::pages::client::client_details_modals::ClientDetailsModals;
use crate::pages::client::hooks::{ClientDetailModal, use_client_details_logic};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ClientDetailsModalProps {
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub client_name: String,
    pub on_close: Callback<MouseEvent>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ClientDetailTab {
    Info,
    RedirectUrls,
    OriginUrls,
    Permissions,
}

#[component]
pub fn ClientDetailsModal(props: &ClientDetailsModalProps) -> Html {
    let state = use_client_details_logic(props.realm_id, props.client_id);

    let on_close_submodal = {
        let active_modal = state.active_modal.clone();
        let refresh = state.refresh.clone();
        Callback::from(move |_: ()| {
            active_modal.set(ClientDetailModal::None);
            refresh.emit(());
        })
    };

    let tab_class = |tab: ClientDetailTab| {
        let base = "px-8 py-4 font-black text-[11px] tracking-[0.2em] border-b-2 transition-all duration-300 uppercase";
        let is_active = *state.active_tab == tab;
        if is_active {
            format!("{} border-blue-500 text-blue-400 bg-blue-500/5", base)
        } else {
            format!(
                "{} border-transparent text-gray-500 hover:text-gray-300 hover:bg-gray-800/30 cursor-pointer",
                base
            )
        }
    };

    html! {
       <div class="flex flex-col space-y-8">
            <div class="flex border-b border-gray-800 bg-gray-900/20 rounded-t-xl overflow-hidden">
                <button onclick={let s = state.active_tab.clone(); move |_| s.set(ClientDetailTab::Info)} class={tab_class(ClientDetailTab::Info)}>{"General"}</button>
                <button onclick={let s = state.active_tab.clone(); move |_| s.set(ClientDetailTab::RedirectUrls)} class={tab_class(ClientDetailTab::RedirectUrls)}>{"Redirects"}</button>
                <button onclick={let s = state.active_tab.clone(); move |_| s.set(ClientDetailTab::OriginUrls)} class={tab_class(ClientDetailTab::OriginUrls)}>{"Origins"}</button>
                <button onclick={let s = state.active_tab.clone(); move |_| s.set(ClientDetailTab::Permissions)} class={tab_class(ClientDetailTab::Permissions)}>{"Permissions"}</button>
            </div>

            <div class="min-h-[400px]">
                {
                    if state.loading {
                        html! {
                            <div class="flex items-center justify-center h-[400px] animate-pulse text-gray-600 font-mono">
                                {"// SYNCING DATA..."}
                            </div>
                        }
                } else {
                        match *state.active_tab {
                            ClientDetailTab::Info => html! { <InfoTab client={state.client.clone()} /> },
                            ClientDetailTab::RedirectUrls => html! {
                                <UrlsTab
                                    urls={state.redirects.clone()}
                                    description={"Authorized redirect URIs."}
                                    on_add={let s = state.active_modal.clone(); Callback::from(move |_| s.set(ClientDetailModal::AddUrl(UrlType::Redirect)))}
                                    on_delete_request={let s = state.active_modal.clone(); Callback::from(move |id| s.set(ClientDetailModal::DeleteUrl(id, UrlType::Redirect)))}
                                />
                            },
                            ClientDetailTab::OriginUrls => html! {
                                <UrlsTab
                                    urls={state.origins.clone()}
                                    description={"Allowed CORS origins."}
                                    on_add={let s = state.active_modal.clone(); Callback::from(move |_| s.set(ClientDetailModal::AddUrl(UrlType::Origin)))}
                                    on_delete_request={let s = state.active_modal.clone(); Callback::from(move |id| s.set(ClientDetailModal::DeleteUrl(id, UrlType::Origin)))}
                                />
                            },
                            ClientDetailTab::Permissions => html! {
                                <PermissionsTab
                                    permissions={state.permissions.clone()}
                                    on_add={let s = state.active_modal.clone(); Callback::from(move |_| s.set(ClientDetailModal::AddPermission))}
                                    on_delete_request={let s = state.active_modal.clone(); Callback::from(move |id| s.set(ClientDetailModal::DeletePermission(id)))}
                                />
                            },
                        }
                    }
                }
            </div>

            <ClientDetailsModals
                realm_id={props.realm_id}
                client_id={props.client_id}
                active_modal={(*state.active_modal).clone()}
                on_close={on_close_submodal}
                on_delete_url={state.on_delete_url.clone()}
                on_delete_perm={state.on_delete_perm.clone()}
            />
        </div>
    }
}
