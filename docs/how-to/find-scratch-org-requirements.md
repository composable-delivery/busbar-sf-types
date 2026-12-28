---
title: Find the scratch org features your metadata needs
description: Derive the features and settings keys that a set of metadata types needs, and compare them with a scratch org definition.
---

# Find the scratch org features your metadata needs

With the `scratch-org-requirements` feature, a type descriptor states what a scratch org needs before it accepts the type. Use it to see what a change adds to `project-scratch-def.json`.

The answer is a list of feature names and of `settings` keys. It does not hold setting values, so it is not a scratch org definition you can use as it is.

## Enable the features

Enable `scratch-org-requirements` and the [category features](./choose-features.md) of the types you ask about:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = [
    "scratch-org-requirements",
    "ai", "apex", "embeddedaiformfg", "marketing",
] }
serde_json = "1"
```

## Ask one type

<!-- example: crates/sf-types/examples/scratch_org_requirements.rs#one-type -->
```rust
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
```

| Answer | Meaning |
|---|---|
| `Baseline` | an Enterprise scratch org with no added feature supports the type |
| `Sample` | the Metadata Coverage Report has a sample definition for the type, with these features and settings keys |
| `NotStated` | neither source states anything. This is not "needs nothing" |
| `NotAComponent` | the type is not deployed on its own |

`ScratchOrgRequirement` is `#[non_exhaustive]`.

## Unite the needs of a set of types

<!-- example: crates/sf-types/examples/scratch_org_requirements.rs#union -->
```rust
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
```

Report `not_stated` to the user with the features. Those types may need a feature that this list does not name.

## Compare with a definition

This function returns what the definition does not name. Read the definition as a `serde_json::Value`.

<!-- example: crates/sf-types/examples/scratch_org_requirements.rs#missing-from-definition -->
```rust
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
```

The whole program, which reads the type names from a `package.xml` and the definition from a file, is [`examples/scratch_org_requirements.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/scratch_org_requirements.rs).

The function compares names only. A settings key that the definition has may still set a different value from the one the type needs.

## Limits of the data

- The data is a snapshot committed with the crate: sample definitions from the Metadata Coverage Report at API 67.0, and the types of one Enterprise scratch org with no added feature at API 68.0. `requirement_sources()` and `baseline_sources()` return this. There is no requirement per API version.
- A sample definition is sufficient by the report and is not shown to be minimal. The union may name a feature you do not need.
- The baseline says nothing about other editions.
- A type is looked up by its Salesforce name.

To check an org that already exists, see [Check what an org does not declare](./check-what-an-org-declares.md).
