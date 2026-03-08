use crate::models::admin::AdminRole;
use uuid::Uuid;
use web_sys::MouseEvent;
use yew::{Callback, Html, Properties, component, html};

#[derive(Properties, PartialEq, Clone)]
pub struct AdminRowProps {
    pub id: Uuid,
    pub first: String,
    pub last: String,
    pub email: String,
    pub role: AdminRole,
    pub current_admin_id: Uuid,
    pub on_delete: Callback<AdminRowProps>,
}

#[component]
pub fn AdminRow(props: &AdminRowProps) -> Html {
    let (label, classes) = props.role.to_config();

    let on_delete = {
        let props = props.clone();
        Callback::from(move |_: MouseEvent| props.on_delete.emit(props.clone()))
    };

    // Don't allow deleting yourself
    let is_self = props.id == props.current_admin_id;

    html! {
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors">
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="text-blue-500 font-bold">{"@"}</span>
                    <code class="text-blue-400 font-mono font-bold tracking-tight bg-blue-900/10 px-2 py-1 rounded">
                        {&props.email}
                    </code>
                </div>
            </td>
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.first}</td>
            <td class="px-6 py-4 text-gray-400 font-medium">{&props.last}</td>
            <td class="px-6 py-4">
                <span class={format!("px-2.5 py-1 rounded-md border text-[10px] font-black tracking-wider {}", classes)}>
                    {label}
                </span>
            </td>
            <td class="px-6 py-5 text-right">
                <div class="flex justify-end items-center gap-2 opacity-40 group-hover:opacity-100 transition-opacity">
                    if !is_self {
                        <button
                            onclick={on_delete}
                            class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider px-2 py-1 transition-colors"
                        >
                            {"Delete"}
                        </button>
                    } else {
                        <span class="text-[11px] font-bold text-gray-700 uppercase tracking-wider px-2 py-1">
                            {"(You)"}
                        </span>
                    }
                </div>
            </td>
        </tr>
    }
}
