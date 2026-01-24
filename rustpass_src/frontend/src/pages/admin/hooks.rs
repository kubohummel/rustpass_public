use uuid::Uuid;
use yew::{hook, use_effect_with, use_state, Callback};
use crate::models::admin::Admin;
use crate::services::admin_service;

pub struct AdminPageState {
    pub admins: Vec::<Admin>,
    pub loading: bool,
    pub refresh: Callback<()>,
}

#[hook]
pub fn use_admin_page_logic(current_realm_id: Uuid) -> AdminPageState {
    let admins = use_state(Vec::<Admin>::new);
    let loading = use_state(|| true);

    {
        let (admins, loading) = (admins.clone(), loading.clone());
        use_effect_with(current_realm_id, move |&r_id| {
            wasm_bindgen_futures::spawn_local(async move {
                loading.set(true);
                admins.set(admin_service::get_all(r_id).await);
                loading.set(false);
            });

            || ()
        });
    }

    let refresh = {
        let (admins, loading) = (admins.clone(), loading.clone());

        Callback::from(move |_| {
            let admins = admins.clone();
            let loading = loading.clone();

            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                admin_service::get_all(current_realm_id).await;
                loading.set(false);
            });
        })
    };


    AdminPageState {
        admins: (*admins).clone(),
        loading: *loading,
        refresh,
    }
}
