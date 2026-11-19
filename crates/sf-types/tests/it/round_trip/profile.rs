use crate::documents;
use crate::json::round_trip;
use busbar_sf_types::LoginFlow;
use busbar_sf_types::TabVisibility;
use busbar_sf_types::UiLoginFlowType;
use busbar_sf_types::{Profile, ProfileTabVisibility};

#[test]
fn profile_round_trips_with_typed_tab_visibility_and_login_flows() {
    let profile: Profile = round_trip(&documents::profile());
    let full_name: Option<String> = profile.full_name.clone();
    let tab: &ProfileTabVisibility = &profile.tab_visibilities[0];
    let visibility: TabVisibility = tab.visibility.clone();
    let login: &LoginFlow = &profile.login_flows[0];
    let ui: UiLoginFlowType = login.ui_login_flow_type.clone();
    assert_eq!(full_name.as_deref(), Some("Order Clerk"));
    assert_eq!(visibility, TabVisibility::DefaultOn);
    assert_eq!(ui, UiLoginFlowType::VisualWorkflow);
}
