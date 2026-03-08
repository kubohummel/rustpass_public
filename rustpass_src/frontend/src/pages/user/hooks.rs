use super::user_row::UserRowProps;
use crate::components::forms::user::user_details_modal::UserDetailTab;
use crate::models::permission_with_assignment::PermissionWithAssignment;
use crate::models::user::{InviteUserDto, UpdateUserDto, User};
use crate::services::user_service;
use uuid::Uuid;
use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub enum UserModal {
    None,
    Invite,
    Edit(UserRowProps),
    Delete(UserRowProps),
    View(UserRowProps),
}

pub struct UsersPageState {
    pub users: Vec<crate::models::user::User>,
    pub loading: bool,
    pub active_modal: UseStateHandle<UserModal>,
    pub refresh: Callback<()>,
    pub on_delete: Callback<Uuid>,
    pub on_update: Callback<(Uuid, UpdateUserDto)>,
}

#[hook]
pub fn use_users_page_logic(realm_id: Uuid) -> UsersPageState {
    let users = use_state(Vec::new);
    let loading = use_state(|| true);
    let active_modal = use_state(|| UserModal::None);

    let refresh = {
        let (users, loading) = (users.clone(), loading.clone());
        Callback::from(move |_: ()| {
            let (users, loading) = (users.clone(), loading.clone());
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                users.set(user_service::get_all(realm_id).await);
                loading.set(false);
            });
        })
    };

    use_effect_with(realm_id, {
        let refresh = refresh.clone();
        move |_| {
            refresh.emit(());
            || ()
        }
    });

    let on_delete = {
        let refresh = refresh.clone();
        Callback::from(move |user_id: Uuid| {
            let refresh = refresh.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if user_service::delete(realm_id, user_id).await {
                    refresh.emit(());
                }
            });
        })
    };

    let on_update = {
        let refresh = refresh.clone();
        Callback::from(move |(id, payload): (Uuid, UpdateUserDto)| {
            let refresh = refresh.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if user_service::update(realm_id, id, payload).await {
                    refresh.emit(());
                }
            });
        })
    };

    UsersPageState {
        users: (*users).clone(),
        loading: *loading,
        active_modal,
        refresh,
        on_delete,
        on_update,
    }
}

pub struct UserDetailsState {
    pub user: Option<User>,
    pub permissions: Vec<PermissionWithAssignment>,
    pub loading: bool,
    pub active_tab: UseStateHandle<UserDetailTab>,
    pub refresh_permissions: Callback<()>,
}

#[hook]
pub fn use_user_details_logic(realm_id: Uuid, user_id: Uuid) -> UserDetailsState {
    let user = use_state(|| None);
    let permissions = use_state(Vec::new);
    let loading = use_state(|| true);
    let active_tab = use_state(|| UserDetailTab::Info);

    let refresh_permissions = {
        let permissions = permissions.clone();
        Callback::from(move |_: ()| {
            let permissions = permissions.clone();
            wasm_bindgen_futures::spawn_local(async move {
                permissions.set(user_service::get_permissions(realm_id, user_id).await);
            });
        })
    };

    use_effect_with((realm_id, user_id), {
        let user = user.clone();
        let permissions = permissions.clone();
        let loading = loading.clone();
        move |(r_id, u_id)| {
            let (r_id, u_id) = (*r_id, *u_id);
            wasm_bindgen_futures::spawn_local(async move {
                let (u_data, p_data) = futures::join!(
                    user_service::get_details(r_id, u_id),
                    user_service::get_permissions(r_id, u_id)
                );
                user.set(u_data);
                permissions.set(p_data);
                loading.set(false);
            });
            || ()
        }
    });

    UserDetailsState {
        user: (*user).clone(),
        permissions: (*permissions).clone(),
        loading: *loading,
        active_tab,
        refresh_permissions: refresh_permissions.reform(|_| ()),
    }
}

#[hook]
pub fn use_permission_actions(
    realm_id: Uuid,
    user_id: Uuid,
    on_success: Callback<Uuid>,
) -> (Option<Uuid>, Callback<(Uuid, bool)>) {
    let toggling_id = use_state(|| None::<Uuid>);

    let handle_toggle = {
        let toggling_id = toggling_id.clone();
        Callback::from(move |(perm_id, is_assigned): (Uuid, bool)| {
            let toggling_id = toggling_id.clone();
            let on_success = on_success.clone();
            toggling_id.set(Some(perm_id));

            wasm_bindgen_futures::spawn_local(async move {
                let success = if is_assigned {
                    user_service::revoke_permission(realm_id, user_id, perm_id).await
                } else {
                    user_service::assign_permission(realm_id, user_id, perm_id).await
                };

                if success {
                    on_success.emit(perm_id);
                }
                toggling_id.set(None);
            });
        })
    };

    (*toggling_id, handle_toggle)
}

pub struct PermissionGroup<'a> {
    pub client_name: String,
    pub perms: Vec<&'a PermissionWithAssignment>,
}

pub fn group_permissions(permissions: &[PermissionWithAssignment]) -> Vec<PermissionGroup<'_>> {
    let mut groups: std::collections::HashMap<String, Vec<&PermissionWithAssignment>> =
        std::collections::HashMap::new();
    for perm in permissions {
        groups
            .entry(perm.client_name.clone())
            .or_default()
            .push(perm);
    }
    let mut sorted: Vec<_> = groups
        .into_iter()
        .map(|(name, perms)| PermissionGroup {
            client_name: name,
            perms,
        })
        .collect();
    sorted.sort_by(|a, b| a.client_name.cmp(&b.client_name));
    sorted
}

pub struct UserInviteState {
    pub email: UseStateHandle<String>,
    pub first_name: UseStateHandle<String>,
    pub last_name: UseStateHandle<String>,
    pub is_loading: bool,
    pub on_submit: Callback<SubmitEvent>,
}

#[hook]
pub fn use_user_invite_logic(
    realm_id: Uuid,
    admin_id: Uuid,
    on_success: Callback<()>,
) -> UserInviteState {
    let email = use_state(String::new);
    let first_name = use_state(String::new);
    let last_name = use_state(String::new);
    let is_loading = use_state(|| false);

    let on_submit = {
        let (email, first, last) = (email.clone(), first_name.clone(), last_name.clone());
        let loading = is_loading.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            loading.set(true);

            let dto = InviteUserDto {
                email: (*email).clone(),
                first_name: (*first).clone(),
                last_name: (*last).clone(),
                user_id: admin_id,
                realm_id,
            };

            let (loading, on_success) = (loading.clone(), on_success.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if user_service::invite(realm_id, &dto).await {
                    on_success.emit(());
                }
                loading.set(false);
            });
        })
    };

    UserInviteState {
        email,
        first_name,
        last_name,
        is_loading: *is_loading,
        on_submit,
    }
}
