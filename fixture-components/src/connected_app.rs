//! The connected app `Built_App`, with no consumer key and no consumer secret.

use busbar_sf_types::metadata::integration::{
    ConnectedApp, ConnectedAppOauthAccessScope, ConnectedAppOauthConfig,
};

/// The member name of the connected app.
pub const APP_MEMBER: &str = "Built_App";

/// Returns `Built_App`: an OAuth connected app that the org gives its own key and secret.
#[must_use]
pub fn built_connected_app() -> ConnectedApp {
    ConnectedApp::new("someone@example.com", "Built App").with_oauth_config(
        ConnectedAppOauthConfig::new("https://login.salesforce.com/services/oauth2/success")
            .with_is_d_pop_enabled(false)
            .with_scopes([
                ConnectedAppOauthAccessScope::Api,
                ConnectedAppOauthAccessScope::RefreshToken,
            ]),
    )
}
