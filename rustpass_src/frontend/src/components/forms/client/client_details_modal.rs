use crate::components::forms::client::info_tab::InfoTab;
use crate::components::forms::client::origin_url_form::OriginUrlForm;
use crate::components::forms::client::origin_urls_tab::OriginUrlsTab;
use crate::components::forms::client::permission_create_form_v2::PermissionCreateFormV2;
use crate::components::forms::client::permissions_tab::PermissionsTab;
use crate::components::forms::client::redirect_url_form::RedirectUrlForm;
use crate::components::forms::client::redirect_urls_tab::RedirectUrlsTab;
use crate::components::{DeleteConfirm, Modal};
use crate::models::client::{Client, OriginUrl, RedirectUrl};
use crate::models::permission::Permission;
use crate::utils::api::{api_delete, api_get};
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
enum DetailTab {
    Info,
    RedirectUrls,
    OriginUrls,
    Permissions,
}

#[component]
pub fn ClientDetailsModal(props: &ClientDetailsModalProps) -> Html {
    let active_tab = use_state(|| DetailTab::Info);
    let client_details = use_state(|| None::<Client>);
    let redirect_urls = use_state(Vec::<RedirectUrl>::new);
    let origin_urls = use_state(Vec::<OriginUrl>::new);
    let permissions = use_state(Vec::<Permission>::new);
    let loading = use_state(|| true);
    let show_add_redirect = use_state(|| false);
    let show_add_origin = use_state(|| false);
    let show_add_permission = use_state(|| false);
    let confirm_delete_redirect = use_state(|| None::<Uuid>);
    let confirm_delete_origin = use_state(|| None::<Uuid>);
    let confirm_delete_permission = use_state(|| None::<Uuid>);

    let realm_id = props.realm_id;
    let client_id = props.client_id;

    // Fetch all data on mount
    {
        let client_details = client_details.clone();
        let redirect_urls = redirect_urls.clone();
        let origin_urls = origin_urls.clone();
        let permissions = permissions.clone();
        let loading = loading.clone();

        use_effect_with((realm_id, client_id), move |(r_id, c_id)| {
            let r_id = *r_id;
            let c_id = *c_id;
            wasm_bindgen_futures::spawn_local(async move {
                // Fetch client details
                let client_path = format!("/realm/{}/client/{}", r_id, c_id);
                if let Ok(response) = api_get(&client_path).await
                    && let Ok(data) = response.json::<Client>().await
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

                // Fetch permissions
                let permissions_path = format!("/realm/{}/permission/client/{}", r_id, c_id);
                if let Ok(response) = api_get(&permissions_path).await
                    && let Ok(data) = response.json::<Vec<Permission>>().await
                {
                    permissions.set(data);
                }

                loading.set(false);
            });
            || ()
        });
    }

    let refresh_data = {
        let redirect_urls = redirect_urls.clone();
        let origin_urls = origin_urls.clone();
        let permissions = permissions.clone();
        Callback::from(move |_| {
            let redirect_urls = redirect_urls.clone();
            let origin_urls = origin_urls.clone();
            let permissions = permissions.clone();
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

                // Fetch permissions
                let permissions_path =
                    format!("/realm/{}/permission/client/{}", realm_id, client_id);
                if let Ok(response) = api_get(&permissions_path).await
                    && let Ok(data) = response.json::<Vec<Permission>>().await
                {
                    permissions.set(data);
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

    let on_permission_success = {
        let show_add_permission = show_add_permission.clone();
        let refresh = refresh_data.clone();
        Callback::from(move |_| {
            show_add_permission.set(false);
            refresh.emit(());
        })
    };

    let on_close_permission_modal = {
        let show_add_permission = show_add_permission.clone();
        Callback::from(move |_: MouseEvent| show_add_permission.set(false))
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

    let on_delete_permission = {
        let confirm_delete = confirm_delete_permission.clone();
        let refresh = refresh_data.clone();
        Callback::from(move |permission_id: Uuid| {
            let confirm_delete = confirm_delete.clone();
            let refresh = refresh.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/permission/{}", realm_id, permission_id);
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
        <div class="w-full max-w-[1400px]">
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
                <button
                    onclick={let s = active_tab.clone(); move |_| s.set(DetailTab::Permissions)}
                    class={tab_class(DetailTab::Permissions)}
                >
                    {"PERMISSIONS"}
                </button>
            </div>

            // Tab content
            <div class="min-h-[400px] max-h-[600px] overflow-y-auto">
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
                            DetailTab::Permissions => html! {
                                <PermissionsTab
                                    permissions={(*permissions).clone()}
                                    on_add={let s = show_add_permission.clone(); Callback::from(move |_| s.set(true))}
                                    on_delete_request={let s = confirm_delete_permission.clone(); Callback::from(move |id| s.set(Some(id)))}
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
                    <DeleteConfirm
                        name={format!("{}", redirect_id)}
                        entity_type={"Redirect URL".to_string()}
                        on_cancel={let s = confirm_delete_redirect.clone(); Callback::from(move |_| s.set(None))}
                        on_confirm={let cb = on_delete_redirect.clone(); move |_| cb.emit(redirect_id)}
                    />
                </Modal>
            }

            if let Some(origin_id) = *confirm_delete_origin {
                <Modal title="Confirm Delete" on_close={let s = confirm_delete_origin.clone(); Callback::from(move |_| s.set(None))}>
                    <DeleteConfirm
                        name={format!("{}", origin_id)}
                        entity_type={"Origin URL".to_string()}
                        on_cancel={let s = confirm_delete_origin.clone(); Callback::from(move |_| s.set(None))}
                        on_confirm={let cb = on_delete_origin.clone(); move |_| cb.emit(origin_id)}
                    />
                </Modal>
            }

            if *show_add_permission {
                <Modal title="Add Permission" on_close={on_close_permission_modal.clone()}>
                    <PermissionCreateFormV2
                        realm_id={realm_id}
                        client_id={client_id}
                        on_success={on_permission_success.clone()}
                        on_cancel={on_close_permission_modal.clone()}
                    />
                </Modal>
            }

            if let Some(permission_id) = *confirm_delete_permission {
                <Modal title="Confirm Delete" on_close={let s = confirm_delete_permission.clone(); Callback::from(move |_| s.set(None))}>
                    <DeleteConfirm
                        name={format!("{}", permission_id)}
                        entity_type={"Permission".to_string()}
                        on_cancel={let s = confirm_delete_permission.clone(); Callback::from(move |_| s.set(None))}
                        on_confirm={let cb = on_delete_permission.clone(); move |_| cb.emit(permission_id)}
                    />
                </Modal>
            }
        </div>
    }
}
