use yew::prelude::*;

#[component]
pub fn GroupsPage() -> Html {
    html! {
        <div class="space-y-6 animate-in fade-in duration-500">
            <div class="flex justify-between items-center px-2">
                <div>
                    <h2 class="text-3xl font-bold tracking-tight">{"Group Management"}</h2>
                    <p class="text-gray-500 text-sm">{"Logical clusters of users with shared permission sets."}</p>
                </div>
                <button class="bg-blue-600 hover:bg-blue-500 text-white px-5 py-2.5 rounded-xl font-bold transition-all shadow-lg shadow-blue-900/20 active:scale-95">
                    {"Create New Group"}
                </button>
            </div>

            <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
                <table class="w-full text-left border-collapse">
                    <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                        <tr>
                            <th class="px-6 py-5">{"Group Name"}</th>
                            <th class="px-6 py-5">{"Description"}</th>
                            <th class="px-6 py-5">{"Reference ID"}</th>
                            <th class="px-6 py-5 text-right">{"Operations"}</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-gray-800/50">
                        <GroupRow name="BigBoss" desc="group with elevated permissions" id={1} />
                        <GroupRow name="Users" desc="Regular users group with standard permissions" id={2} />
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct GroupRowProps {
    pub name: String,
    pub desc: String,
    pub id: i64,
}

#[component]
fn GroupRow(props: &GroupRowProps) -> Html {
    html! {
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors">
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="text-blue-500 font-bold">{"#"}</span>
                    <code class="text-blue-400 font-mono font-bold tracking-tight bg-blue-900/10 px-2 py-1 rounded">
                        {&props.name}
                    </code>
                </div>
            </td>
            <td class="px-6 py-4 text-gray-400 text-sm italic">
                {&props.desc}
            </td>
            <td class="px-6 py-4">
                <span class="px-2 py-1 rounded bg-gray-950 border border-gray-800 text-gray-500 font-mono text-[10px]">
                    {format!("ID: {:0>3}", props.id)}
                </span>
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