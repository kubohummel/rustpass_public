use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum OidcAuthResponse {
    Redirect {
        redirect_to: String,
    },

    LoginRequired {
        login_url: String,
    },

    ErrorRedirect {
        redirect_to: String,
        error: String,
        state: Option<String>,
    },
}
