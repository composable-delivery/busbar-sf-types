//! The connected app `Built_App`, with no consumer key and no consumer secret.

use busbar_sf_types::metadata::integration::{
    ConnectedApp, ConnectedAppOauthAccessScope, ConnectedAppOauthConfig,
};

/// The member name of the connected app.
pub const APP_MEMBER: &str = "Built_App";

/// Returns `Built_App`: an OAuth connected app that the org gives its own key and secret.
#[must_use]
pub fn built_connected_app() -> ConnectedApp {
    ConnectedApp {
        contact_email: "someone@example.com".to_owned(),
        label: "Built App".to_owned(),
        oauth_config: Some(ConnectedAppOauthConfig {
            callback_url: "https://login.salesforce.com/services/oauth2/success".to_owned(),
            is_d_pop_enabled: Some(false),
            scopes: vec![
                ConnectedAppOauthAccessScope::Api,
                ConnectedAppOauthAccessScope::RefreshToken,
            ],
            ..ConnectedAppOauthConfig::default()
        }),
        ..ConnectedApp::default()
    }
}
