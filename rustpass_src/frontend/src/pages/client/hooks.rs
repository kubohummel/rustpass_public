use crate::models::client::{Client, CreateClientDto};
use crate::pages::client::client_row::ClientRowProps;
use crate::services::client_service;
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
                if client_service::create(realm_id, client_id, dto).await {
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
