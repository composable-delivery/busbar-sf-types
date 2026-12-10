use crate::documents;
use crate::json::round_trip;
use busbar_sf_types::ApexClass;
use busbar_sf_types::PackageVersion;

#[test]
fn apex_class_round_trips_with_content_and_typed_package_versions() {
    let class: ApexClass = round_trip(&documents::apex_class());
    let full_name: Option<String> = class.full_name.clone();
    let content: Option<String> = class.content.clone();
    let versions: &[PackageVersion] = &class.package_versions;
    assert_eq!(full_name.as_deref(), Some("OrderService"));
    assert!(content.is_some());
    assert_eq!(versions[0].namespace.as_deref(), Some("acme"));
}
