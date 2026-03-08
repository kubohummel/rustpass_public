use uuid::Uuid;
use web_sys::MouseEvent;
use yew::{Callback, Html, Properties, component, html};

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
pub fn ClientRow(props: &ClientRowProps) -> Html {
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
