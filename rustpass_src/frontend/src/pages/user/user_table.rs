use crate::models::user::User;
use crate::pages::user::user_row::UserRowProps;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct UserTableProps {
    pub loading: bool,
    pub users: Vec<User>,
    pub on_view: Callback<UserRowProps>,
    pub on_edit: Callback<UserRowProps>,
    pub on_delete: Callback<UserRowProps>,
}

#[component]
pub fn UserTable(props: &UserTableProps) -> Html {
    html! {
        <div class="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden backdrop-blur-sm">
            <table class="w-full text-left border-collapse">
                <thead class="bg-gray-800/30 text-gray-500 uppercase text-[10px] tracking-[0.15em] font-black border-b border-gray-800">
                    <tr>
                        <th class="px-6 py-5">{"Email Address"}</th>
                        <th class="px-6 py-5">{"First Name"}</th>
                        <th class="px-6 py-5">{"Last Name"}</th>
                        <th class="px-6 py-5 text-right">{"Operations"}</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-gray-800/50">
                    {
                        if props.loading {
                            html! { <tr><td colspan="5" class="px-6 py-8 text-center text-gray-500">{"Loading user..."}</td></tr> }
                        } else if props.users.is_empty() {
                            html! { <tr><td colspan="5" class="px-6 py-8 text-center text-gray-500">{"No user found."}</td></tr> }
                        } else {
                            html! {
                                <>
                                    { for props.users.iter().map(|user| {
                                        html! {
                                            <UserRow
                                                key={user.id.to_string()}
                                                id={user.id}
                                                email={user.email.clone()}
                                                first={user.first_name.clone()}
                                                last={user.last_name.clone()}
                                                on_view={props.on_view.clone()}
                                                on_edit={props.on_edit.clone()}
                                                on_delete={props.on_delete.clone()}
                                            />
                                        }
                                    })}
                                </>
                            }
                        }
                    }
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn UserRow(props: &UserRowProps) -> Html {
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
        <tr class="border-b border-gray-800/50 hover:bg-blue-500/[0.03] transition-colors group cursor-pointer" onclick={on_view}>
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
            <td class="px-6 py-5 text-right">
                <div class="flex justify-end items-center gap-2 opacity-40 group-hover:opacity-100 transition-opacity">
                    <button onclick={let e = on_edit.clone(); move |ev: MouseEvent| { ev.stop_propagation(); e.emit(ev); }} class="text-[11px] font-bold text-gray-500 hover:text-blue-400 uppercase tracking-wider px-2 py-1">{"Edit"}</button>
                    <div class="w-px h-3 bg-gray-800"></div>
                    <button onclick={let d = on_delete.clone(); move |ev: MouseEvent| { ev.stop_propagation(); d.emit(ev); }} class="text-[11px] font-bold text-gray-500 hover:text-red-500 uppercase tracking-wider px-2 py-1">{"Delete"}</button>
                </div>
            </td>
        </tr>
    }
}
