use crate::components::sidebar_item::SidebarItem;
use crate::models::realm::Realm;
use crate::router::Route;
use crate::utils::api::api_post;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SidebarProps {
    pub current_realm: Option<Realm>,
    pub current_user_id: Uuid,
    pub is_superuser: bool,
    pub on_open_settings: Callback<()>,
}

#[component]
pub fn Sidebar(props: &SidebarProps) -> Html {
    let on_settings_click = {
        let cb = props.on_open_settings.clone();
        move |_| cb.emit(())
    };

    let on_logout = Callback::from(move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            let _ = api_post("/auth/logout", &serde_json::json!({})).await;

            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                let _ = storage.remove_item("auth_token");
                let _ = storage.remove_item("refresh_token");
            }

            if let Some(window) = web_sys::window() {
                let _ = window.location().set_href("/login");
            }
        });
        ()
    });

    let r_id = props.current_realm.as_ref().map(|r| r.id);
    let u_id = props.current_user_id;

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
                if let Some(r_id) = r_id {
                    <SidebarItem route={Route::Clients { realm_id: r_id }} label="Clients" />
                    <SidebarItem route={Route::Users { realm_id: r_id }} label="Users" />
                    <SidebarItem route={Route::Admins { realm_id: r_id }} label="Admins" />
                    <SidebarItem route={Route::Groups { realm_id: r_id }} label="Groups" />
                    <SidebarItem route={Route::Permissions { realm_id: r_id }} label="Permissions" />
                    <div class="border-t border-gray-800/50">
                        <SidebarItem route={Route::Settings { realm_id: r_id, user_id: u_id } } label="Settings" />
                    </div>
                }
            </nav>

            <div class="p-4 bg-gray-950/40 space-y-4">
                <button
                    onclick={on_logout}
                    class="w-full flex items-center gap-3 px-4 py-3 rounded-2xl text-gray-500 hover:text-red-400 hover:bg-red-500/5 transition-all group active:scale-95"
                >
                    <svg class="w-5 h-5 transition-transform group-hover:-translate-x-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1" />
                    </svg>
                    <span class="font-bold text-sm">{"Logout"}</span>
                </button>

                <div class="px-2 pt-2 border-t border-gray-800/30">
                     <h2 class="text-lg font-black tracking-tighter text-gray-800 transition-colors">{"RUSTPASS"}</h2>
                </div>
            </div>
        </aside>
    }
}
