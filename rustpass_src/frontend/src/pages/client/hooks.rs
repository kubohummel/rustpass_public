use crate::components::forms::client::client_details_modal::ClientDetailTab;
use crate::models::client::{Client, CreateClientDto, Url, UrlType};
use crate::models::permission::Permission;
use crate::pages::client::client_row::ClientRowProps;
use crate::services::client_service;
use crate::services::client_service::CreatePermissionDto;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub enum ClientModal {
    None,
    Create,
    Edit(ClientRowProps),
    Delete(ClientRowProps),
    View(ClientRowProps),
}

#[derive(Clone, PartialEq)]
pub enum ClientDetailModal {
    None,
    AddUrl(UrlType),
    DeleteUrl(Uuid, UrlType),
    AddPermission,
    DeletePermission(Uuid),
}

pub struct ClientsPageState {
    pub clients: Vec<Client>,
    pub loading: bool,
    pub active_modal: UseStateHandle<ClientModal>,
    pub on_delete: Callback<Uuid>,
    pub refresh: Callback<()>,
}

#[hook]
pub fn use_clients_page_logic(realm_id: Uuid) -> ClientsPageState {
    let clients = use_state(Vec::new);
    let loading = use_state(|| true);
    let active_modal = use_state(|| ClientModal::None);

    let refresh = {
        let (clients, loading) = (clients.clone(), loading.clone());
        Callback::from(move |_: ()| {
            let (clients, loading) = (clients.clone(), loading.clone());
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                clients.set(client_service::get_all(realm_id).await);
                loading.set(false);
            });
        })
    };

    use_effect_with(realm_id, {
        let refresh = refresh.clone();
        move |_| {
            refresh.emit(());
            || ()
        }
    });

    let on_delete = {
        let refresh = refresh.clone();
        Callback::from(move |client_id: Uuid| {
            let refresh = refresh.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if client_service::delete(realm_id, client_id).await {
                    refresh.emit(());
                }
            });
        })
    };

    ClientsPageState {
        clients: (*clients).clone(),
        loading: *loading,
        active_modal,
        on_delete,
        refresh,
    }
}

pub struct ClientFormState {
    pub name: UseStateHandle<String>,
    pub description: UseStateHandle<String>,
    pub error: UseStateHandle<Option<String>>,
    pub loading: bool,
    pub on_submit: Callback<SubmitEvent>,
}

#[hook]
pub fn use_client_form_logic(
    realm_id: Uuid,
    client_id: Option<Uuid>,
    on_success: Callback<()>,
) -> ClientFormState {
    let name = use_state(String::new);
    let description = use_state(String::new);
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);

    let on_submit = {
        let (name, desc, error, loading) = (
            name.clone(),
            description.clone(),
            error.clone(),
            loading.clone(),
        );
        let on_success = on_success.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            if name.len() < 2 {
                error.set(Some("Client name is too short".to_string()));
                return;
            }

            let (name, desc, error, loading, on_success) = (
                (*name).clone(),
                (*desc).clone(),
                error.clone(),
                loading.clone(),
                on_success.clone(),
            );

            loading.set(true);
            error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let dto = CreateClientDto {
                    realm_id,
                    name,
                    description: desc,
                };
                if client_service::save(realm_id, client_id, dto).await {
                    on_success.emit(());
                } else {
                    error.set(Some("Failed to create client".to_string()));
                }
                loading.set(false);
            });
        })
    };

    ClientFormState {
        name,
        description,
        error,
        loading: *loading,
        on_submit,
    }
}
pub struct ClientDetailsState {
    pub client: Option<Client>,
    pub redirects: Vec<Url>,
    pub origins: Vec<Url>,
    pub permissions: Vec<Permission>,
    pub loading: bool,
    pub active_tab: UseStateHandle<ClientDetailTab>,
    pub active_modal: UseStateHandle<ClientDetailModal>,
    pub refresh: Callback<()>,
    pub on_delete_url: Callback<(Uuid, UrlType)>,
    pub on_delete_perm: Callback<Uuid>,
}

#[hook]
pub fn use_client_details_logic(realm_id: Uuid, client_id: Uuid) -> ClientDetailsState {
    let client = use_state(|| None);
    let redirects = use_state(Vec::new);
    let origins = use_state(Vec::new);
    let permissions = use_state(Vec::new);
    let loading = use_state(|| true);
    let active_tab = use_state(|| ClientDetailTab::Info);

    let active_modal = use_state(|| ClientDetailModal::None);

    let refresh = {
        let (client, redirects, origins, perms, loading) = (
            client.clone(),
            redirects.clone(),
            origins.clone(),
            permissions.clone(),
            loading.clone(),
        );

        Callback::from(move |_: ()| {
            let (client, redirects, origins, perms, loading) = (
                client.clone(),
                redirects.clone(),
                origins.clone(),
                perms.clone(),
                loading.clone(),
            );

            wasm_bindgen_futures::spawn_local(async move {
                let (c_data, r_urls, o_urls, p_data) = futures::join!(
                    client_service::get_details(realm_id, client_id),
                    client_service::get_urls(realm_id, client_id, UrlType::Redirect),
                    client_service::get_urls(realm_id, client_id, UrlType::Origin),
                    client_service::get_client_permissions(realm_id, client_id)
                );
                client.set(Some(c_data));
                redirects.set(r_urls);
                origins.set(o_urls);
                perms.set(p_data);
                loading.set(false);
            });
        })
    };

    let on_delete_url = {
        let active_modal = active_modal.clone();
        let refresh = refresh.clone();
        let realm_id = realm_id;
        let client_id = client_id;

        Callback::from(move |(url_id, url_type): (Uuid, UrlType)| {
            let active_modal = active_modal.clone();
            let refresh = refresh.clone();

            wasm_bindgen_futures::spawn_local(async move {
                if client_service::delete_client_url(realm_id, client_id, url_id, url_type).await {
                    active_modal.set(ClientDetailModal::None);

                    refresh.emit(());
                }
            });
        })
    };

    let on_delete_perm = {
        let active_modal = active_modal.clone();

        let refresh = refresh.clone();
        Callback::from(move |perm_id: Uuid| {
            let active_modal = active_modal.clone();

            let refresh = refresh.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if client_service::delete_permission(realm_id, perm_id).await {
                    active_modal.set(ClientDetailModal::None);

                    refresh.emit(());
                }
            });
        })
    };

    use_effect_with((realm_id, client_id), {
        let refresh = refresh.clone();
        move |_| {
            refresh.emit(());
            || ()
        }
    });

    ClientDetailsState {
        client: (*client).clone().flatten(), // TODO ?
        redirects: (*redirects).clone(),
        origins: (*origins).clone(),
        permissions: (*permissions).clone(),
        loading: *loading,
        active_tab,
        active_modal,
        refresh,
        on_delete_url,
        on_delete_perm,
    }
}

pub struct PermissionFormState {
    pub name: UseStateHandle<String>,
    pub description: UseStateHandle<String>,
    pub error: UseStateHandle<Option<String>>,
    pub loading: bool,
    pub on_submit: Callback<SubmitEvent>,
}

#[hook]
pub fn use_permission_form_logic(
    realm_id: Uuid,
    client_id: Uuid,
    on_success: Callback<()>,
) -> PermissionFormState {
    let name = use_state(String::new);
    let description = use_state(String::new);
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);

    let on_submit = {
        let (name, desc, error, loading) = (
            name.clone(),
            description.clone(),
            error.clone(),
            loading.clone(),
        );
        let on_success = on_success.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            if name.len() < 3 {
                error.set(Some("Permission name is too short".into()));
                return;
            }

            let (name, desc, error, loading, on_success) = (
                (*name).clone(),
                (*desc).clone(),
                error.clone(),
                loading.clone(),
                on_success.clone(),
            );

            loading.set(true);
            error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let dto = CreatePermissionDto {
                    name,
                    description: desc,
                };
                if client_service::create_permission(realm_id, client_id, dto).await {
                    on_success.emit(());
                } else {
                    error.set(Some("Failed to create permission".into()));
                }
                loading.set(false);
            });
        })
    };

    PermissionFormState {
        name,
        description,
        error,
        loading: *loading,
        on_submit,
    }
}

pub struct UrlFormState {
    pub url: UseStateHandle<String>,
    pub error: UseStateHandle<Option<String>>,
    pub loading: bool,
    pub on_submit: Callback<SubmitEvent>,
}

#[hook]
pub fn use_url_form_logic(
    realm_id: Uuid,
    client_id: Uuid,
    url_type: UrlType,
    on_success: Callback<()>,
) -> UrlFormState {
    let url = use_state(String::new);
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);

    let on_submit = {
        let (url_handle, error, loading) = (url.clone(), error.clone(), loading.clone());
        let on_success = on_success.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let val = (*url_handle).clone();

            if val.len() < 3 {
                error.set(Some("URL is too short".into()));
                return;
            }
            if !val.starts_with("http://") && !val.starts_with("https://") {
                error.set(Some("URL must start with http:// or https://".into()));
                return;
            }

            loading.set(true);
            error.set(None);

            let (error, loading, on_success) = (error.clone(), loading.clone(), on_success.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if client_service::add_client_url(realm_id, client_id, url_type, val).await {
                    on_success.emit(());
                } else {
                    error.set(Some(format!("Failed to add {}", url_type.label())));
                }
                loading.set(false);
            });
        })
    };

    UrlFormState {
        url,
        error,
        loading: *loading,
        on_submit,
    }
}
