use yew::prelude::*;

#[component]
pub fn StartPage() -> Html {
    html! {
        <div class="space-y-8 animate-in fade-in duration-500">
            <div>
                <h2 class="text-3xl font-bold">{"Dashboard Overview"}</h2>
                <p class="text-gray-400">{"Welcome back, Commander."}</p>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
                <StatCard title="Total Items" value="1,248" delta="+12" />
                <StatCard title="Security Score" value="98%" delta="Solid" />
                <StatCard title="Users Active" value="42" delta="Live" />
            </div>

            <div class="bg-gray-900 border border-gray-800 rounded-2xl p-6 shadow-2xl">
                <h3 class="text-xl font-semibold mb-4">{"Recent Activity"}</h3>
                <div class="space-y-4 text-sm text-gray-400">
                    <p>{"• User 'admin' updated realm settings"}</p>
                    <p>{"• New vault item created in 'Finance'"}</p>
                    <p>{"• 3 failed login attempts blocked from IP 192.168.1.1"}</p>
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct StatProps { title: String, value: String, delta: String }

#[component]
fn StatCard(props: &StatProps) -> Html {
    html! {
        <div class="bg-gray-900 border border-gray-800 p-6 rounded-2xl hover:border-blue-500/50 transition-colors group">
            <p class="text-sm text-gray-500 font-medium">{&props.title}</p>
            <div class="flex items-baseline gap-2 mt-2">
                <h4 class="text-3xl font-bold group-hover:text-blue-400 transition-colors">{&props.value}</h4>
                <span class="text-xs text-green-500 font-mono">{&props.delta}</span>
            </div>
        </div>
    }
}