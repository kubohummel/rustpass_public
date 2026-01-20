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
                    if let Ok(_) = api_delete(&url).await {
                        on_refresh.emit(());
                        close.emit(());
                    }
                });
            }
        })
    };

    html! {
        <div class="fixed inset-0 z-[60] flex items-center justify-center bg-black/80 backdrop-blur-sm p-4">
            <div class="w-full max-w-2xl bg-gray-900 border border-gray-800 rounded-2xl shadow-2xl overflow-hidden flex flex-col">
                if let Some(realm_to_edit) = &*active_form {
                    <div class="p-6">
                        <RealmForm
                            realm={realm_to_edit.clone()}
                            on_success={on_form_success}
                            on_cancel={let af = active_form.clone(); Callback::from(move |_| af.set(None))}
                        />
                    </div>
                } else if let Some(realm) = &*item_to_delete {
                    <div class="p-6">
                        <DeleteConfirm
                            name={realm.name.clone()}
                            entity_type="Realm"
                            on_cancel={close_all_subviews.reform(|_| ())}
                            on_confirm={on_delete_confirm}
                        />
                    </div>
                } else {
                    <>
                        // Header
                        <div class="p-6 border-b border-gray-800 flex justify-between items-center bg-gray-900/50">
                            <div>
                                <h2 class="text-xl font-bold text-white">{"Realm Management"}</h2>
                                <p class="text-xs text-gray-500">{"Switch between realms or modify their properties."}</p>
                            </div>
                            <button
                                onclick={let c = props.on_close.clone(); move |_| c.emit(())}
                                class="p-2 text-gray-500 hover:text-white hover:bg-gray-800 rounded-lg transition-colors"
                            >
                                {"✕"}
                            </button>
                        </div>

                        // List Area
                        <div class="p-6 space-y-3 max-h-[60vh] overflow-y-auto custom-scrollbar bg-black/20">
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
                                    <div class={classes!(
                                        "flex", "items-center", "justify-between", "p-4", "rounded-xl", "border", "transition-all", "duration-200", "group" ,"relative",
                                        if is_active {
                                            "bg-blue-600/10 border-blue-500/50 shadow-[0_0_15px_rgba(59,130,246,0.1)]"
                                        } else {
                                            "bg-gray-800/30 border-gray-800 hover:border-gray-600 hover:bg-gray-800/50"
                                        }
                                    )}>
                                        // Clickable Area for Selection
                                        <div
                                            onclick={move |_| on_select.emit(r_select.clone())}
                                            class="flex-1 cursor-pointer pr-4"
                                        >
                                            <div class="flex items-center gap-3 mb-1">
                                                <div class={classes!(
                                                    "font-bold", "transition-colors",
                                                    if is_active { "text-blue-400" } else { "text-gray-200 group-hover:text-white" }
                                                )}>{&r.name}</div>
                                                if is_active {
                                                    <span class="text-[9px] bg-blue-500/20 text-blue-400 border border-blue-500/30 px-2 py-0.5 rounded-md font-black uppercase tracking-widest">
                                                        {"Active"}
                                                    </span>
                                                }
                                            </div>
                                            <div class="text-xs text-gray-500 italic line-clamp-1 group-hover:text-gray-400 transition-colors font-medium">
                                                {&r.description}
                                            </div>
                                        </div>

                                        // Operations (styled like Users page)
                                        <div class="flex items-center gap-3 shrink-0">
                                            <button
                                                onclick={move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    af.set(Some(Some(r_edit.clone())))
                                                }}
                                                class="text-[11px] font-bold text-gray-500 hover:text-blue-400 uppercase tracking-wider transition-colors px-2 py-1"
                                            >
                                                {"Edit"}
                                            </button>
                                            <div class="w-px h-3 bg-gray-800"></div>
                                            <button
                                                onclick={move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    itd.set(Some(r_del.clone()))
                                                }}
                                                class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider transition-colors px-2 py-1"
                                            >
                                                {"Delete"}
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>

                        // Footer with Create Button
                        <div class="p-6 border-t border-gray-800 bg-gray-900/50">
                            <button
                                onclick={let af = active_form.clone(); move |_| af.set(Some(None))}
                                class="w-full py-3.5 bg-blue-600 hover:bg-blue-500 text-white rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-[0.98] flex items-center justify-center gap-2"
                            >
                                <span class="text-lg">{"+"}</span>
                                {"Create New Realm"}
                            </button>
                        </div>
                    </>
                }
            </div>
        </div>
    }
}
