use crate::app_state::AppState;
use uuid::Uuid;

pub fn issuer(state: &AppState, realm_name: Uuid) -> String {
    format!(
        "{}/realms/{}",
        state.cfg.frontend_url.trim_end_matches('/'),
        realm_name
    )
}
