//! Derive the scratch org features and settings that a set of metadata types needs, and compare
//! them with a scratch org definition.
//!
//! ```sh
//! cargo run -p busbar-sf-types --example scratch_org_requirements --features scratch-org-requirements,packaging,ai,apex,embeddedaiformfg,marketing,objects
//! ```
//!
//! The manifest is written in the example. The definition it is compared with is
//! `tests/fixtures/org/scratch-def.json`. The fixtures are a git submodule and are not part of
//! the published package, so run this in a checkout with `git submodule update --init`.
//!
//! Limits:
//!
//! - Setting values are not provided. The table holds the keys of each `settings` object
//!   only, so the result is not a scratch org definition that can be used as it is.
//! - A sample definition is sufficient by Salesforce's Metadata Coverage Report and is not
//!   shown to be minimal.
//! - A type the table states nothing for is not a type that needs nothing.
//! - The data is a snapshot; `requirement_sources` and `baseline_sources` say of what.

use busbar_sf_types::descriptor::{
    baseline_sources, catalog, requirement_sources, ScratchOrgRequirements, TypeDescriptor,
};
use busbar_sf_types::packaging::packages::Package;
use busbar_sf_types::traits::XmlSerializable;

/// The components a change adds to a project.
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Package xmlns="http://soap.sforce.com/2006/04/metadata">
    <types><members>Invoicing</members><name>ApexClass</name></types>
    <types><members>Invoice__c</members><name>CustomObject</name></types>
    <types><members>Churn</members><name>AIScoringModelDefinition</name></types>
    <types><members>Influence</members><name>CampaignInfluenceModel</name></types>
    <types><members>Forecast</members><name>AccountForecastSettings</name></types>
    <version>68.0</version>
</Package>"#;

/// The component types a manifest names. A name that no compiled type has is an error: it
/// would otherwise add nothing to the requirements without saying so. A `Settings` entry, which
/// names settings types by member, is not handled here and is such an error.
fn types_of(manifest: &Package) -> Result<Vec<&'static TypeDescriptor>, String> {
    let catalog = catalog();
    let mut types = Vec::new();
    for entry in &manifest.types {
        let before = types.len();
        types.extend(
            catalog
                .types_named(&entry.name)
                .filter(|descriptor| descriptor.kind().is_metadata_component()),
        );
        if types.len() == before {
            return Err(format!("`{}` is not compiled in", entry.name));
        }
    }
    Ok(types)
}

// region: missing-from-definition
/// Returns the features and the setting keys of `needs` that the scratch org definition
/// `definition` does not name.
fn missing_from(
    needs: &busbar_sf_types::descriptor::ScratchOrgRequirements,
    definition: &serde_json::Value,
) -> (Vec<&'static str>, Vec<&'static str>) {
    // A definition writes a feature in any case, and some with a quantity, as `NAME:10`.
    let features: Vec<String> = definition["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|feature| feature.as_str())
        .map(|feature| feature.split(':').next().unwrap_or(feature).to_uppercase())
        .collect();
    (
        needs
            .features()
            .iter()
            .copied()
            .filter(|need| !features.iter().any(|have| have == need))
            .collect(),
        needs
            .settings()
            .iter()
            .copied()
            .filter(|key| definition["settings"].get(key).is_none())
            .collect(),
    )
}
// endregion

fn one_type() {
    // region: one-type
    use busbar_sf_types::descriptor::{Described, ScratchOrgRequirement};
    use busbar_sf_types::metadata::ai::AIScoringModelDefinition;
    use busbar_sf_types::metadata::apex::ApexClass;
    use busbar_sf_types::metadata::marketing::CampaignInfluenceModel;

    assert_eq!(
        ApexClass::DESCRIPTOR.scratch_org_requirement(),
        ScratchOrgRequirement::Baseline
    );
    match AIScoringModelDefinition::DESCRIPTOR.scratch_org_requirement() {
        ScratchOrgRequirement::Sample(sample) => {
            assert_eq!(sample.features(), ["AGENTFORCEFORPARTNERS"]);
            assert_eq!(sample.settings(), ["industriesSettings"]);
        }
        other => panic!("a sample definition was expected, not {other:?}"),
    }
    // Nothing is stated. That is not the same as needing nothing.
    assert_eq!(
        CampaignInfluenceModel::DESCRIPTOR.scratch_org_requirement(),
        ScratchOrgRequirement::NotStated
    );
    // endregion
}

fn union_of_types() {
    // region: union
    use busbar_sf_types::descriptor::{Described, ScratchOrgRequirements};
    use busbar_sf_types::metadata::ai::AIScoringModelDefinition;
    use busbar_sf_types::metadata::embeddedaiformfg::AccountForecastSettings;
    use busbar_sf_types::metadata::marketing::CampaignInfluenceModel;

    let needs = ScratchOrgRequirements::of([
        AIScoringModelDefinition::DESCRIPTOR,
        AccountForecastSettings::DESCRIPTOR,
        CampaignInfluenceModel::DESCRIPTOR,
    ]);
    assert_eq!(
        needs.features(),
        ["AGENTFORCEFORPARTNERS", "EMBEDDEDAIFORMFG"]
    );
    assert_eq!(
        needs.settings(),
        ["industriesManufacturingSettings", "industriesSettings"]
    );
    assert_eq!(needs.not_stated(), ["CampaignInfluenceModel"]);
    // endregion
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    one_type();
    union_of_types();

    let manifest = Package::from_metadata_xml(MANIFEST)?;
    let needs = ScratchOrgRequirements::of(types_of(&manifest)?);

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/org/scratch-def.json"
    );
    let definition: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let (features, settings) = missing_from(&needs, &definition);
    assert_eq!(features, ["AGENTFORCEFORPARTNERS"]);
    assert_eq!(
        settings,
        ["industriesManufacturingSettings", "industriesSettings"]
    );
    assert_eq!(needs.not_stated(), ["CampaignInfluenceModel"]);

    for source in requirement_sources().iter().chain(baseline_sources()) {
        println!("source: {} ({})", source.label(), source.api_version());
    }
    println!("needed features: {}", needs.features().join(", "));
    println!("needed settings keys: {}", needs.settings().join(", "));
    println!("add to the definition, feature: {}", features.join(", "));
    println!(
        "add to the definition, settings (values not provided): {}",
        settings.join(", ")
    );
    println!("nothing stated for: {}", needs.not_stated().join(", "));
    Ok(())
}
