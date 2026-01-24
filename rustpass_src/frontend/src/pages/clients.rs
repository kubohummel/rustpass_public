use crate::components::forms::client::client_details_modal::ClientDetailsModal;
use crate::components::forms::client::client_form::ClientForm;
use crate::components::{DeleteConfirm, Modal};
use crate::models::client::Client;
use crate::utils::api::{api_delete, api_get};
use uuid::Uuid;
use yew::prelude::*;
use crate::components::modal::ModalSize;

#[derive(Properties, PartialEq, Clone)]
pub struct ClientsPageProps {
    pub current_realm_id: Uuid,
}

#[component]
pub fn ClientsPage(props: &ClientsPageProps) -> Html {
    let clients = use_state(Vec::<Client>::new);
    let loading = use_state(|| true);
    let is_create_open = use_state(|| false);
    let client_to_edit = use_state(|| None::<ClientRowProps>);
    let client_to_delete = use_state(|| None::<ClientRowProps>);
    let client_to_view = use_state(|| None::<ClientRowProps>);
    let current_realm_id = props.current_realm_id;

    // Fetch clients on mount
    {
        let clients = clients.clone();
        let loading = loading.clone();
        use_effect_with(current_realm_id, move |&r_id| {
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/client", r_id);
                if let Ok(response) = api_get(&path).await
                    && let Ok(data) = response.json::<Vec<Client>>().await
                {
                    clients.set(data);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let refresh_clients = {
        let clients = clients.clone();
        let loading = loading.clone();
        Callback::from(move |_| {
            let clients = clients.clone();
            let loading = loading.clone();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                let path = format!("/realm/{}/client", current_realm_id);
                if let Ok(response) = api_get(&path).await
                    && let Ok(data) = response.json::<Vec<Client>>().await
                {
                    clients.set(data);
                }
                loading.set(false);
            });
        })
    };

    let on_close_all = {
        let is_create_open = is_create_open.clone();
        let client_to_edit = client_to_edit.clone();
        let client_to_delete = client_to_delete.clone();
        let client_to_view = client_to_view.clone();
        let refresh = refresh_clients.clone();
        Callback::from(move |_: ()| {
            is_create_open.set(false);
            client_to_edit.set(None);
            client_to_delete.set(None);
            client_to_view.set(None);
            refresh.emit(());
        })
    };

    let on_close_modal = {
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| on_close_all.emit(()))
    };

    let on_confirm_delete = {
        let client_to_delete = client_to_delete.clone();
        let on_close_all = on_close_all.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(client) = (*client_to_delete).as_ref() {
                let client_id = client.id;
                let on_close_all = on_close_all.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let path = format!("/realm/{}/client/{}", current_realm_id, client_id);
                    let _ = api_delete(&path).await;
                    on_close_all.emit(());
                });
            }
        })
    };

    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"Client Applications"}</h2>
                    <p class="text-gray-500 text-sm">{"Registered OIDC/OAuth2 clients for this cryptographic realm."}</p>
                </div>
                <button
                    onclick={let s = is_create_open.clone(); move |_| s.set(true)}
                    class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95"
                >
                    {"Register New Client"}
                </button>
            </div>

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
                            if *loading {
                                html! { <tr><td colspan="5" class="px-6 py-8 text-center text-gray-500">{"Loading clients..."}</td></tr> }
                            } else if clients.is_empty() {
                                html! { <tr><td colspan="5" class="px-6 py-8 text-center text-gray-500">{"No clients configured."}</td></tr> }
                            } else {
                                html! {
                                    <>
                                        { for (*clients).iter().map(|client| {
                                            html! {
                                                <ClientRow
                                                    key={client.id.to_string()}
                                                    id={client.id}
                                                    name={client.name.clone()}
                                                    description={client.description.clone()}
                                                    created_at={client.created_at.clone()}
                                                    on_view={
                                                        let s = client_to_view.clone();
                                                        Callback::from(move |c| s.set(Some(c)))
                                                    }
                                                    on_edit={
                                                        let s = client_to_edit.clone();
                                                        Callback::from(move |c| s.set(Some(c)))
                                                    }
                                                    on_delete={
                                                        let s = client_to_delete.clone();
                                                        Callback::from(move |c| s.set(Some(c)))
                                                    }
                                                />
                                            }
                                        })}
                                    </>
                                }
                            }
                        }
                    </tbody>
                </table>
            </div>

            if *is_create_open {
                <Modal title="Register Application" on_close={on_close_modal.clone()}>
                    <ClientForm
                        realm_id={current_realm_id}
                        client_id={None}
                        initial_name={None::<String>}
                        initial_description={None::<String>}
                        on_success={on_close_all.clone()}
                        on_cancel={on_close_modal.clone()}
                    />
                </Modal>
            }

            if let Some(client) = &*client_to_edit {
                <Modal title="Edit Client" on_close={on_close_modal.clone()}>
                    <ClientForm
                        realm_id={current_realm_id}
                        client_id={Some(client.id)}
                        initial_name={Some(client.name.clone())}
                        initial_description={client.description.clone()}
                        on_success={on_close_all.clone()}
                        on_cancel={on_close_modal.clone()}
                    />
                </Modal>
            }

            if let Some(client) = &*client_to_delete {
                <Modal title="Confirm Deletion" on_close={on_close_modal.clone()}>
                    <DeleteConfirm
                        name={client.name.clone()}
                        entity_type="Client"
                        on_cancel={on_close_modal.clone()}
                        on_confirm={on_confirm_delete.clone()}
                    />
                </Modal>
            }

            if let Some(client) = &*client_to_view {
                <Modal title="Client Details" size={ModalSize::Large} on_close={on_close_modal.clone()}>
                    <ClientDetailsModal
                        realm_id={current_realm_id}
                        client_id={client.id}
                        client_name={client.name.clone()}
                        on_close={on_close_modal.clone()}
                    />
                </Modal>
            }
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct ClientRowProps {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: String,
    pub on_view: Callback<ClientRowProps>,
    pub on_edit: Callback<ClientRowProps>,
    pub on_delete: Callback<ClientRowProps>,
}

#[component]
fn ClientRow(props: &ClientRowProps) -> Html {
    let on_view = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_view.emit(props.clone()))
    };

    let on_edit = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_edit.emit(props.clone()))
    };

    let on_delete = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_delete.emit(props.clone()))
    };

    html! {
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors group cursor-pointer" onclick={on_view.clone()}>
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="text-blue-500 font-bold">{"#"}</span>
                    <code class="text-blue-400 font-mono font-bold tracking-tight bg-blue-900/10 px-2 py-1 rounded">
                        {&props.name}
                    </code>
                </div>
            </td>
            <td class="px-6 py-4 text-gray-400 text-sm italic">
                {&props.description}
            </td>
            <td class="px-6 py-4 text-gray-500 font-mono text-[11px]">
                {&props.created_at}
            </td>
            <td class="px-6 py-5 text-right">
                <div class="flex justify-end items-center gap-2 opacity-40 group-hover:opacity-100 transition-opacity">
                    <button
                        onclick={let e = on_edit.clone(); move |ev: MouseEvent| { ev.stop_propagation(); e.emit(ev); }}
                        class="text-[11px] font-bold text-gray-500 hover:text-blue-400 uppercase tracking-wider px-2 py-1 transition-colors"
                    >
                        {"Edit"}
                    </button>
                    <div class="w-px h-3 bg-gray-800"></div>
                    <button
                        onclick={let d = on_delete.clone(); move |ev: MouseEvent| { ev.stop_propagation(); d.emit(ev); }}
                        class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider px-2 py-1 transition-colors"
                    >
                        {"Delete"}
                    </button>
                </div>
            </td>
        </tr>
    }
}
