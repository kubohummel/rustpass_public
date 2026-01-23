use std::sync::Arc;
use axum::extract::{Query, State};
use tower_cookies::Cookies;
use uuid::Uuid;
use crate::app_state::AppState;
use crate::domain::models::sso::auth_query::OidcAuthQuery;
use crate::domain::models::sso::prompt::Prompt;

pub async fn oidc_auth(
    State(state): State<Arc<AppState>>,
    cookies: Cookies,
    realm_id: Uuid,
    query: Query<OidcAuthQuery>
) {
    let sso_session_cookie = cookies.get("SSO_SESSION").map(|c| c.value().to_string());

    let validated = match validate_authorize_request(&state, &realm, &q).await {
        Ok(v) => v,
        Err(e) => {
            // If redirect_uri is valid we redirect errors there,
            // otherwise show local error page.
            return auth_error_response(&state, &realm, &q, e).await;
        }
    };

    //check if client requests force login
    let force_login = matches!(validated.prompt, Prompt::Login);

    let user_session = if !force_login {
        if let Some(sso_id) = sso_session_cookie {
            state.sessions.get_session(&sso_id).await //todo redis
        } else {
            None
        }
    } else {
        None
    };

    if matches!(validated.prompt, Prompt::None) && user_session.is_none() {
        return redirect_oauth_error(
            &validated.redirect_uri,
            "login_required",
            "User not logged in",
            validated.state.as_deref(),
        );
    }

    if let Some(session) = user_session {
        let code = ""; //todo create tmp auth code
        // let code = state
        //     .codes
        //     .mint_code(MintCodeInput {
        //         realm: validated.realm.clone(),
        //         client_id: validated.client.client_id.clone(),
        //         user_id: session.user_id,
        //         redirect_uri: validated.redirect_uri.clone(),
        //         scopes: validated.scopes.clone(),
        //         nonce: validated.nonce.clone(),
        //         pkce: validated.pkce.clone(),
        //     })
        //     .await;

        return redirect_success(&validated.redirect_uri, &code, validated.state.as_deref());
    }

    //todo create auth session here

    (StatusCode::OK, body).into_response()


}