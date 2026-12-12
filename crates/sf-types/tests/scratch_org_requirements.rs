//! What the `scratch-org-requirements` feature adds: the requirement a descriptor states, the
//! union over a set of types, and the sources of the table.
//!
//! The descriptors are those of generated types, so the answers are those the committed
//! `type-requirements.json` and `baseline-types.json` give: `ApexClass` is in the baseline;
//! `CustomObject` is in the baseline and has a sample definition too; `AIScoringModelDefinition`
//! and `AccountForecastSettings` have a sample definition and are not in the baseline;
//! `CampaignInfluenceModel` is a type of the report with no sample definition;
//! `AiAgentDefinition` is in neither file. `AIFeatureExtractor` is a nested value type and
//! `InstalledPackageBundleVersion` a Tooling record, so no requirement applies to them. The
//! whole table is checked against the files over the whole catalog in `requirement_table.rs`.

use busbar_sf_types::descriptor::{
    baseline_sources, requirement_sources, Described, ScratchOrgRequirement,
    ScratchOrgRequirements, TypeDescriptor, TypeKind,
};
use busbar_sf_types::metadata::ai::{
    AIFeatureExtractor, AIScoringModelDefinition, AiAgentDefinition,
};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::embeddedaiformfg::AccountForecastSettings;
use busbar_sf_types::metadata::marketing::CampaignInfluenceModel;
use busbar_sf_types::metadata::objects::CustomObject;
use busbar_sf_types::packaging::packages::InstalledPackageBundleVersion;

const APEX_CLASS: &TypeDescriptor = ApexClass::DESCRIPTOR;
const CUSTOM_OBJECT: &TypeDescriptor = CustomObject::DESCRIPTOR;
const SCORING_DEFINITION: &TypeDescriptor = AIScoringModelDefinition::DESCRIPTOR;
const FORECAST_SETTINGS: &TypeDescriptor = AccountForecastSettings::DESCRIPTOR;
const INFLUENCE_MODEL: &TypeDescriptor = CampaignInfluenceModel::DESCRIPTOR;
const AGENT_DEFINITION: &TypeDescriptor = AiAgentDefinition::DESCRIPTOR;
const FEATURE_EXTRACTOR: &TypeDescriptor = AIFeatureExtractor::DESCRIPTOR;
const TOOLING_RECORD: &TypeDescriptor = InstalledPackageBundleVersion::DESCRIPTOR;

/// No generated component has no Salesforce name, so this one is built by hand.
static COMPONENT_WITH_NO_SALESFORCE_NAME: TypeDescriptor = TypeDescriptor::new(
    "Unnamed",
    None,
    TypeKind::MetadataComponent,
    "tests",
    "tests",
);

/// No generated type of a kind that is no component has the Salesforce name of a baseline type,
/// so this one is built by hand under the name `ApexClass`.
static NESTED_VALUE_UNDER_A_BASELINE_NAME: TypeDescriptor = TypeDescriptor::new(
    "ApexClass",
    Some("ApexClass"),
    TypeKind::NestedValue,
    "tests",
    "tests",
);

fn sample(descriptor: &TypeDescriptor) -> (&'static [&'static str], &'static [&'static str]) {
    match descriptor.scratch_org_requirement() {
        ScratchOrgRequirement::Sample(sample) => (sample.features(), sample.settings()),
        other => panic!(
            "{} has {other:?}, and a sample definition was expected",
            descriptor.rust_name()
        ),
    }
}

#[test]
fn a_type_the_baseline_lists_is_baseline() {
    assert_eq!(
        APEX_CLASS.scratch_org_requirement(),
        ScratchOrgRequirement::Baseline
    );
}

#[test]
fn the_baseline_takes_precedence_over_a_sample_definition() {
    assert_eq!(
        CUSTOM_OBJECT.scratch_org_requirement(),
        ScratchOrgRequirement::Baseline
    );
}

#[test]
fn a_type_outside_the_baseline_has_the_features_and_settings_of_its_sample_definition() {
    assert_eq!(
        sample(SCORING_DEFINITION),
        (&["AGENTFORCEFORPARTNERS"][..], &["industriesSettings"][..])
    );
    assert_eq!(
        sample(FORECAST_SETTINGS),
        (
            &["EMBEDDEDAIFORMFG"][..],
            &["industriesManufacturingSettings"][..]
        )
    );
}

#[test]
fn a_component_in_neither_file_and_a_component_with_no_sample_definition_are_not_stated() {
    for descriptor in [AGENT_DEFINITION, INFLUENCE_MODEL] {
        assert_eq!(
            descriptor.scratch_org_requirement(),
            ScratchOrgRequirement::NotStated,
            "{}",
            descriptor.rust_name()
        );
    }
}

#[test]
fn a_type_that_is_no_component_is_not_a_component() {
    for descriptor in [
        FEATURE_EXTRACTOR,
        TOOLING_RECORD,
        &NESTED_VALUE_UNDER_A_BASELINE_NAME,
        &COMPONENT_WITH_NO_SALESFORCE_NAME,
    ] {
        assert_eq!(
            descriptor.scratch_org_requirement(),
            ScratchOrgRequirement::NotAComponent,
            "{}",
            descriptor.rust_name()
        );
    }
}

#[test]
fn the_union_of_a_mixed_set_is_the_exact_features_settings_and_unstated_names() {
    let needs = ScratchOrgRequirements::of([
        APEX_CLASS,
        CUSTOM_OBJECT,
        SCORING_DEFINITION,
        FORECAST_SETTINGS,
        INFLUENCE_MODEL,
        AGENT_DEFINITION,
        FEATURE_EXTRACTOR,
        TOOLING_RECORD,
        &COMPONENT_WITH_NO_SALESFORCE_NAME,
    ]);
    assert_eq!(
        needs.features(),
        ["AGENTFORCEFORPARTNERS", "EMBEDDEDAIFORMFG"]
    );
    assert_eq!(
        needs.settings(),
        ["industriesManufacturingSettings", "industriesSettings"]
    );
    assert_eq!(
        needs.not_stated(),
        ["AiAgentDefinition", "CampaignInfluenceModel"]
    );
}

#[test]
fn the_union_is_the_same_whatever_the_order_and_the_repeats() {
    let once = ScratchOrgRequirements::of([FORECAST_SETTINGS, SCORING_DEFINITION, INFLUENCE_MODEL]);
    let again = ScratchOrgRequirements::of([
        INFLUENCE_MODEL,
        SCORING_DEFINITION,
        INFLUENCE_MODEL,
        FORECAST_SETTINGS,
        SCORING_DEFINITION,
    ]);
    assert_eq!(once, again);
    assert_eq!(once.not_stated(), ["CampaignInfluenceModel"]);
}

#[test]
fn baseline_and_not_a_component_types_add_nothing_to_the_union() {
    let needs =
        ScratchOrgRequirements::of([APEX_CLASS, CUSTOM_OBJECT, FEATURE_EXTRACTOR, TOOLING_RECORD]);
    assert_eq!(needs, ScratchOrgRequirements::of([]));
}

#[test]
fn the_union_serializes_to_its_three_lists() {
    let needs =
        ScratchOrgRequirements::of([SCORING_DEFINITION, FORECAST_SETTINGS, INFLUENCE_MODEL]);
    let json = serde_json::to_value(&needs).expect("the union serializes");
    let expected = serde_json::json!({
        "features": ["AGENTFORCEFORPARTNERS", "EMBEDDEDAIFORMFG"],
        "settings": ["industriesManufacturingSettings", "industriesSettings"],
        "not_stated": ["CampaignInfluenceModel"],
    });
    assert_eq!(json, expected);
}

#[test]
fn the_sources_are_those_of_the_requirements_and_baseline_files() {
    let pages: Vec<_> = requirement_sources()
        .iter()
        .map(|source| (source.api_version(), source.label()))
        .collect();
    assert_eq!(pages, [("67.0", "Metadata Coverage Report")]);
    let orgs: Vec<_> = baseline_sources()
        .iter()
        .map(|source| (source.api_version(), source.label()))
        .collect();
    assert_eq!(
        orgs,
        [("68.0", "Enterprise scratch org with no added feature")]
    );
}
