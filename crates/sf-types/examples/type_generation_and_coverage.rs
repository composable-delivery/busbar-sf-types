//! Answers "which Cargo feature do I need for the type X" from the type descriptors, and prints
//! the dependency line for a set of types.
//!
//! ```text
//! cargo run -p busbar-sf-types --example type_generation_and_coverage --features all-types
//! cargo run -p busbar-sf-types --example type_generation_and_coverage --features all-types -- Flow Layout
//! ```
//!
//! It needs `all-types`, a large build: a descriptor is compiled with its type, so a build
//! holds no descriptor of a type whose feature is off. The names are Salesforce type names.
//! The descriptors cover metadata, settings and packaging types; the records of `sobjects`
//! have their own features (`sobject-…`) and are not in this catalog.

use busbar_sf_types::descriptor::{catalog, Catalog};
use std::collections::{BTreeMap, BTreeSet};

/// The features that compile each type named `name`. More than one declaration source can
/// declare a name, so there can be more than one.
// region: features-of-a-type
fn features_of(catalog: &Catalog, name: &str) -> BTreeSet<&'static str> {
    catalog
        .types_named(name)
        .map(|found| found.feature())
        .collect()
}
// endregion

// region: minimal-features
/// Adds to `into` every feature that `feature` turns on, directly or not.
fn enabled_by(catalog: &Catalog, feature: &str, into: &mut BTreeSet<&'static str>) {
    let Some(descriptor) = catalog.feature(feature) else {
        return;
    };
    for &other in descriptor.enables() {
        if into.insert(other) {
            enabled_by(catalog, other, into);
        }
    }
}

/// Removes from `wanted` each feature that another one of them turns on already.
fn without_implied(catalog: &Catalog, wanted: &BTreeSet<&'static str>) -> Vec<&'static str> {
    let mut implied = BTreeSet::new();
    for feature in wanted {
        enabled_by(catalog, feature, &mut implied);
    }
    wanted.difference(&implied).copied().collect()
}
// endregion

fn main() {
    let catalog = catalog();

    // region: find
    for (name, feature) in [
        ("ApexClass", "apex"),
        ("CustomObject", "objects"),
        ("CustomField", "objects"),
        ("PermissionSet", "permissions"),
        ("Flow", "flows"),
    ] {
        assert_eq!(features_of(&catalog, name), BTreeSet::from([feature]));
    }
    // A name that no type has, and the name of an sObject record that no other type has.
    assert!(features_of(&catalog, "ApexClas").is_empty());
    assert!(features_of(&catalog, "PermissionSetAssignment").is_empty());
    // endregion

    // region: implied
    // A category feature turns on the categories that its types refer to.
    let apex = catalog.feature("apex").expect("`apex` is generated");
    assert_eq!(apex.enables(), ["common", "packaging"]);
    assert_eq!(
        without_implied(&catalog, &BTreeSet::from(["apex", "packaging", "objects"])),
        ["apex", "objects"]
    );
    // Only the features that the generator writes are listed.
    assert!(catalog.feature("all-types").is_some());
    assert!(catalog.feature("registry").is_none());
    // endregion

    let given: Vec<String> = std::env::args().skip(1).collect();
    let names = if given.is_empty() {
        ["ApexClass", "CustomObject", "PermissionSet", "Flow"]
            .map(str::to_owned)
            .to_vec()
    } else {
        given
    };

    let mut found = BTreeMap::new();
    for name in &names {
        let features = features_of(&catalog, name);
        if features.is_empty() {
            println!("{name}: no metadata, settings or packaging type has this name");
        } else {
            println!(
                "{name}: {}",
                features.iter().copied().collect::<Vec<_>>().join(", ")
            );
            found.insert(name.as_str(), features);
        }
    }
    let wanted = found.values().flatten().copied().collect();
    let features = without_implied(&catalog, &wanted);
    println!(
        "\nbusbar-sf-types = {{ version = \"{}\", features = {features:?} }}",
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "{} types are compiled into this build, API version {}",
        catalog.types().len(),
        busbar_sf_types::API_VERSION
    );
}
