use crate::documents;
use crate::json::round_trip;
use busbar_sf_types::{PermissionSet, PermissionSetTabSetting};

#[test]
fn permission_set_round_trips_with_its_full_name() {
    let set: PermissionSet = round_trip(&documents::permission_set());
    let full_name: Option<String> = set.full_name.clone();
    let tab: &PermissionSetTabSetting = &set.tab_settings[0];
    assert_eq!(full_name.as_deref(), Some("Order_Manager"));
    assert_eq!(tab.tab, "Order__c");
}
