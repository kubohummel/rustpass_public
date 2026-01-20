use crate::components::DeleteConfirm;
use crate::components::realm_form::RealmForm;
use crate::models::realm::Realm;
use crate::utils::api::api_delete;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct RealmManagementProps {
    pub realms: Vec<Realm>,
    pub current_realm_id: Option<Uuid>,
    pub on_close: Callback<()>,
    pub on_refresh: Callback<()>,
    pub on_select: Callback<Realm>,
}

#[component]
pub fn RealmManagementModal(props: &RealmManagementProps) -> Html {
    let active_form = use_state(|| None::<Option<Realm>>);
    let item_to_delete = use_state(|| None::<Realm>);

    let on_form_success = {
        let active_form = active_form.clone();
        let on_refresh = props.on_refresh.clone();
        Callback::from(move |_| {
            active_form.set(None);
            on_refresh.emit(());
        })
    };

    let close_all_subviews = {
        let active_form = active_form.clone();
        let item_to_delete = item_to_delete.clone();
        Callback::from(move |_| {
            active_form.set(None);
            item_to_delete.set(None);
        })
    };

    let on_delete_confirm = {
        let item_to_delete = item_to_delete.clone();
        let on_refresh = props.on_refresh.clone();
        let close = close_all_subviews.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(realm) = &*item_to_delete {
                let id = realm.id;
                let on_refresh = on_refresh.clone();
                let close = close.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let url = format!("http://127.0.0.1:8888/realm/{}", id);
                    if (api_delete(&url).await).is_ok() {
                        on_refresh.emit(());
                        close.emit(());
                    }
                });
            }
        })
    };

    html! {
        <div class="fixed inset-0 z-[60] flex items-center justify-center bg-black/80 backdrop-blur-sm">
            <div class="w-full max-w-2xl p-6 bg-gray-900 border border-gray-800 rounded-xl shadow-2xl">
                if let Some(realm_to_edit) = &*active_form {
                    <RealmForm
                        realm={realm_to_edit.clone()}
                        on_success={on_form_success}
                        on_cancel={let af = active_form.clone(); Callback::from(move |_| af.set(None))}
                    />
                } else if let Some(realm) = &*item_to_delete {
                    <DeleteConfirm
                        name={realm.name.clone()}
                        entity_type="Realm"
                        on_cancel={close_all_subviews.reform(|_| ())}
                        on_confirm={on_delete_confirm}
                    />
                } else {
                    <>
                        <div class="flex justify-between items-center mb-6">
                            <h2 class="text-xl font-bold">{"Manage Realms"}</h2>
                            <button onclick={let c = props.on_close.clone(); move |_| c.emit(())} class="text-gray-500 hover:text-white">{"✕"}</button>
                        </div>

                        <div class="space-y-3 max-h-[60vh] overflow-y-auto pr-2">
                            {for props.realms.iter().map(|realm| {
                                let r = realm.clone();
                                let r_edit = r.clone();
                                let r_del = r.clone();
                                let r_select = r.clone();

                                let af = active_form.clone();
                                let itd = item_to_delete.clone();
                                let on_select = props.on_select.clone();

                                let is_active = Some(r.id) == props.current_realm_id;

                                html! {
                                    <div class="flex items-center justify-between p-4 bg-gray-800/40 border border-gray-700 rounded-lg group">
                                        <div
                                            onclick={move |_| on_select.emit(r_select.clone())}
                                            class="flex-1 cursor-pointer"
                                        >
                                            <div class="flex items-center gap-3">
                                                <div class="font-bold text-gray-200">{&r.name}</div>
                                                if is_active {
                                                    <span class="text-[9px] bg-blue-500 text-white px-2 py-0.5 rounded-full uppercase tracking-tighter">{"Active"}</span>
                                                }
                                            </div>
                                            <div class="text-xs text-gray-500 italic line-clamp-1">{&r.description}</div>
                                        </div>
                                        <div class="flex gap-4 ml-4 transition-opacity">
                                            <button
                                                onclick={move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    af.set(Some(Some(r_edit.clone())))
                                                }}
                                                class="text-xs text-blue-400 hover:text-blue-300">
                                                {"Edit"}
                                            </button>
                                            <button
                                                onclick={move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    itd.set(Some(r_del.clone()))
                                                }}
                                                class="text-xs text-red-500 hover:text-red-400"
                                            >
                                                {"Delete"}
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>

                        <div class="mt-6 pt-6 border-t border-gray-800">
                            <button
                                onclick={let af = active_form.clone(); move |_| af.set(Some(None))}
                                class="w-full py-3 bg-blue-600/20 hover:bg-blue-600 text-blue-400 hover:text-white border border-blue-600/30 rounded-xl font-bold transition-all">
                                {"+ Create New Realm"}
                            </button>
                        </div>
                    </>
                }
            </div>
        </div>
    }
}
