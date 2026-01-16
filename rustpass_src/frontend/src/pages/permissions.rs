use yew::prelude::*;

#[component]
pub fn PermissionsPage() -> Html {
    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"Permission Catalog"}</h2>
                    <p class="text-gray-500 text-sm">{"Granular access keys available within the realm."}</p>
                </div>
                <button class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95">
                    {"Add Permission"}
                </button>
            </div>

            <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm shadow-2xl">
                <table class="w-full text-left border-collapse">
                    <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                        <tr>
                            <th class="px-6 py-5">{"Permission Key"}</th>
                            <th class="px-6 py-5">{"Description"}</th>
                            <th class="px-6 py-5">{"Usage Counts"}</th>
                            <th class="px-6 py-5 text-right">{"Operations"}</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-gray-800/50">
                        <PermissionRow name="manage_users" desc="Permission to manage users" groups=1 users=1 />
                        <PermissionRow name="view_reports" desc="Permission to view reports" groups=2 users=1 />
                        <PermissionRow name="edit_settings" desc="Permission to edit settings" groups=1 users=1 />
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct PermRowProps {
    pub name: String,
    pub desc: String,
    pub groups: i32,
    pub users: i32,
}

#[component]
fn PermissionRow(props: &PermRowProps) -> Html {
    html! {
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors">
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="text-blue-500 font-bold">{"#"}</span>
                    <code class="text-blue-400 font-mono font-bold tracking-tight">
                        {&props.name}
                    </code>
                </div>
            </td>
            <td class="px-6 py-4 text-gray-400 text-sm italic">
                {&props.desc}
            </td>
            <td class="px-6 py-4">
                <div class="flex gap-4 items-center">
                    <div class="flex flex-col">
                        <span class="text-[9px] text-gray-600 uppercase font-black tracking-tighter">{"Groups"}</span>
                        <span class="text-gray-300 font-mono text-xs">{props.groups}</span>
                    </div>
                    <div class="w-px h-6 bg-gray-800" />
                    <div class="flex flex-col">
                        <span class="text-[9px] text-gray-600 uppercase font-black tracking-tighter">{"Users"}</span>
                        <span class="text-gray-300 font-mono text-xs">{props.users}</span>
                    </div>
                </div>
            </td>
            <td class="px-6 py-4 text-right">
                <div class="flex justify-end items-center gap-3">
                  <button class="text-gray-600 hover:text-blue-400 transition-colors px-2">{"Edit"}</button>
                    <button class="text-gray-600 hover:text-red-500 transition-colors px-2">{"Delete"}</button>
                </div>
            </td>
        </tr>
    }
}