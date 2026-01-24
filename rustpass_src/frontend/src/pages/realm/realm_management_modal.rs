use crate::components::DeleteConfirm;
use crate::components::forms::realm::realm_form::RealmForm;
use crate::models::realm::Realm;
use crate::pages::realm::hooks::{RealmModal, use_realm_management_logic};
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
    let state = use_realm_management_logic(props.on_refresh.clone());

    let close_subview = {
        let active_modal = state.active_modal.clone();
        Callback::from(move |_: MouseEvent| active_modal.set(RealmModal::None))
    };

    let close_internal = {
        let active_modal = state.active_modal.clone();
        let on_refresh = props.on_refresh.clone();
        Callback::from(move |_: ()| {
            active_modal.set(RealmModal::None);
            on_refresh.emit(());
        })
    };

    html! {
        <div class="fixed inset-0 z-[60] flex items-center justify-center bg-black/80 backdrop-blur-sm p-4">
            <div class="w-full max-w-2xl bg-gray-900 border border-gray-800 rounded-2xl shadow-2xl overflow-hidden flex flex-col">
                {
                    match (*state.active_modal).clone() {
                        RealmModal::Create => html! {
                            <div class="p-6">
                                <RealmForm
                                    realm={None}
                                    on_success={close_internal.clone()}
                                    on_cancel={close_internal.clone()}
                                />
                         </div>
                        },
                        RealmModal::Edit(realm_data) => html! {
                            <div class="p-6">
                                <RealmForm
                                    realm={Some(realm_data)}
                                    on_success={close_internal.clone()}
                                    on_cancel={close_internal}
                        />
                            </div>
                        },
                        RealmModal::Delete(realm) => html! {
                            <div class="p-6">
                                <DeleteConfirm
                                    name={realm.name}
                                    entity_type="Realm"
                                    on_cancel={close_subview.clone()}
                                    on_confirm={let on_del = state.on_delete_confirm.clone(); move |_| on_del.emit(())}
                                />
                            </div>
                        },
                        RealmModal::None => render_main_list(props, state.active_modal.clone()),
                    }
                }
            </div>
        </div>
    }
}

fn render_main_list(
    props: &RealmManagementProps,
    active_modal: UseStateHandle<RealmModal>,
) -> Html {
    html! {
        <>
            <div class="p-6 border-b border-gray-800 flex justify-between items-center bg-gray-900/50">
                <div>
                    <h2 class="text-xl font-bold text-white">{"Realm Management"}</h2>
                    <p class="text-xs text-gray-500">{"Switch between realms or modify properties."}</p>
                </div>
                <button
                    onclick={let c = props.on_close.clone(); move |_| c.emit(())}
                    class="p-2 text-gray-500 hover:text-white hover:bg-gray-800 rounded-lg transition-colors"
                >
                    {"✕"}
                </button>
            </div>

            <div class="p-6 space-y-3 max-h-[60vh] overflow-y-auto custom-scrollbar bg-black/20">
                {for props.realms.iter().map(|realm| {
                    let r = realm.clone();
                    let is_active = Some(r.id) == props.current_realm_id;
                    let on_select = props.on_select.clone();

                    let r_edit = r.clone();
                    let r_del = r.clone();

                    let am_edit = active_modal.clone();
                    let am_del = active_modal.clone();

                    html! {
                        <div class={classes!(
                            "flex", "items-center", "justify-between", "p-4", "rounded-xl", "border", "transition-all", "duration-200", "group",
                            if is_active { "bg-blue-600/10 border-blue-500/50 shadow-[0_0_15px_rgba(59,130,246,0.1)]" }
                            else { "bg-gray-800/30 border-gray-800 hover:border-gray-600 hover:bg-gray-800/50" }
                        )}>
                            <div onclick={move |_| on_select.emit(r.clone())} class="flex-1 cursor-pointer pr-4">
                                <div class="flex items-center gap-3 mb-1">
                                    <div class={classes!(
                                        "font-bold", "transition-colors",
                                        if is_active { "text-blue-400" } else { "text-gray-200 group-hover:text-white" }
                                    )}>{&r_edit.name}</div>
                                    if is_active {
                                        <span class="text-[9px] bg-blue-500/20 text-blue-400 border border-blue-500/30 px-2 py-0.5 rounded-md font-black uppercase tracking-widest">
                                            {"Active"}
                                        </span>
                                    }
                                </div>
                                <div class="text-xs text-gray-500 italic line-clamp-1 group-hover:text-gray-400 transition-colors font-medium">
                                    {&r_edit.description}
                                </div>
                            </div>

                            <div class="flex items-center gap-3 shrink-0">
                                <button
                                    onclick={move |e: MouseEvent| { e.stop_propagation(); am_edit.set(RealmModal::Edit(r_edit.clone())) }}
                                    class="text-[11px] font-bold text-gray-500 hover:text-blue-400 uppercase tracking-wider transition-colors px-2 py-1"
                                >
                                    {"Edit"}
                                </button>
                                <div class="w-px h-3 bg-gray-800"></div>
                                <button
                                    onclick={move |e: MouseEvent| { e.stop_propagation(); am_del.set(RealmModal::Delete(r_del.clone())) }}
                                    class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider transition-colors px-2 py-1"
                                >
                                    {"Delete"}
                                </button>
                            </div>
                        </div>
                    }
                })}
            </div>

            <div class="p-6 border-t border-gray-800 bg-gray-900/50">
                <button
                    onclick={move |_| active_modal.set(RealmModal::Create)}
                    class="w-full py-3.5 bg-blue-600 hover:bg-blue-500 text-white rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-[0.98] flex items-center justify-center gap-2"
                >
                    <span class="text-lg">{"+"}</span>
                    {"Create New Realm"}
                </button>
            </div>
        </>
    }
}
