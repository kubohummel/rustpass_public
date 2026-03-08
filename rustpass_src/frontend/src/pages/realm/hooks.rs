use crate::models::realm::{Realm, RealmPayload};
use crate::services::realm_service;
use web_sys::SubmitEvent;
use yew::{Callback, UseStateHandle};
use yew::{hook, use_state};

#[derive(Clone, PartialEq)]
pub enum RealmModal {
    None,
    Create,
    Edit(Realm),
    Delete(Realm),
}

pub struct RealmManagementState {
    pub active_modal: UseStateHandle<RealmModal>,
    pub on_delete_confirm: Callback<()>,
}

#[hook]
pub fn use_realm_management_logic(on_refresh: Callback<()>) -> RealmManagementState {
    let active_modal = use_state(|| RealmModal::None);

    let on_delete_confirm = {
        let active_modal = active_modal.clone();
        let on_refresh = on_refresh.clone();
        Callback::from(move |_: ()| {
            if let RealmModal::Delete(realm) = (*active_modal).clone() {
                let id = realm.id;
                let active_modal = active_modal.clone();
                let on_refresh = on_refresh.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    if crate::services::realm_service::delete_realm(id).await {
                        active_modal.set(RealmModal::None);
                        on_refresh.emit(());
                    }
                });
            }
        })
    };

    RealmManagementState {
        active_modal,
        on_delete_confirm,
    }
}

pub struct RealmFormState {
    pub name: UseStateHandle<String>,
    pub description: UseStateHandle<String>,
    pub error: UseStateHandle<Option<String>>,
    pub loading: UseStateHandle<bool>,
    pub on_submit: Callback<SubmitEvent>,
}

#[hook]
pub fn use_realm_form_logic(
    initial_realm: Option<Realm>,
    on_success: Callback<()>,
) -> RealmFormState {
    let name = use_state(|| {
        initial_realm
            .as_ref()
            .map(|r| r.name.clone())
            .unwrap_or_default()
    });
    let description = use_state(|| {
        initial_realm
            .as_ref()
            .map(|r| r.description.clone())
            .unwrap_or_default()
    });
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);

    let on_submit = {
        let (name_handle, desc_handle, error, loading) = (
            name.clone(),
            description.clone(),
            error.clone(),
            loading.clone(),
        );
        let realm_id = initial_realm.map(|r| r.id);
        let on_success = on_success.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let name_val = (*name_handle).clone();
            let desc_val = (*desc_handle).clone();

            if name_val.trim().is_empty() {
                error.set(Some("Name is required".into()));
                return;
            }

            loading.set(true);
            error.set(None);

            let (error, loading, on_success) = (error.clone(), loading.clone(), on_success.clone());

            let payload = RealmPayload {
                name: name_val,
                description: desc_val,
            };

            wasm_bindgen_futures::spawn_local(async move {
                if realm_service::save_realm(realm_id, payload).await {
                    on_success.emit(());
                } else {
                    error.set(Some("Failed to save realm. Please try again.".into()));
                }
                loading.set(false);
            });
        })
    };

    RealmFormState {
        name,
        description,
        error,
        loading,
        on_submit,
    }
}
