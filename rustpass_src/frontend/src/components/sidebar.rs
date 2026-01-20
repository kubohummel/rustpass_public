use crate::components::sidebar_item::SidebarItem;
use crate::models::realm::Realm;
use crate::router::Route;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SidebarProps {
    pub current_realm: Option<Realm>,
    pub is_superuser: bool,
    pub on_open_settings: Callback<()>,
}

#[component]
pub fn Sidebar(props: &SidebarProps) -> Html {
    let on_settings_click = {
        let cb = props.on_open_settings.clone();
        move |_| cb.emit(())
    };

    let r_id = props.current_realm.as_ref().map(|r| r.id);

    html! {
        <aside class="w-64 bg-gray-900 border border-gray-800 m-4 rounded-3xl flex flex-col shadow-2xl overflow-hidden">
            <div class="p-6 border-b border-gray-800/50">
                <div class="flex items-center justify-between group">
                    <div>
                        <p class="text-[10px] font-black text-blue-500 uppercase tracking-[0.2em]">{"Current Realm"}</p>
                        <h1 class="text-xl font-bold truncate text-white">
                            { if let Some(r) = &props.current_realm { &r.name } else { "Loading..." } }
                        </h1>
                        if let Some(r) = &props.current_realm {
                            <p class="text-[11px] text-gray-500 italic truncate max-w-[150px]">
                                { &r.description }
                            </p>
                        }
                    </div>

                    if props.is_superuser {
                        <div class="flex gap-1">
                            <button
                                onclick={on_settings_click}
                                class="p-2 rounded-xl hover:bg-gray-800 text-gray-500 hover:text-blue-400 transition-all active:scale-90"
                            >
                                <span class="text-sm">{"⚙"}</span>
                            </button>
                        </div>
                    }
                </div>
            </div>

            <nav class="flex-1 px-3 py-6 space-y-1">
                <SidebarItem route={Route::Start} label="Dashboard" />
                {
                    if let Some(id) = r_id {
                        html! {
                            <>
                                <SidebarItem route={Route::Users { realm_id: id }} label="Users" />
                                <SidebarItem route={Route::Groups { realm_id: id }} label="Groups" />
                                <SidebarItem route={Route::Permissions { realm_id: id }} label="Permissions" />
                            </>
                        }
                    } else {
                        html! { <div class="px-4 py-2 text-xs text-gray-600 italic">{"Select a realm..."}</div> }
                    }
                }

                <div class="border-t border-gray-800/50">
                    <SidebarItem route={Route::Settings} label="Settings" />
                </div>
            </nav>

            <div class="p-6 bg-gray-950/40">
                 <h2 class="text-lg font-black tracking-tighter text-gray-700">{"RUSTPASS"}</h2>
            </div>
        </aside>
    }
}
