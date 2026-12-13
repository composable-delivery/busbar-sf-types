//! [`ListedValue`], [`Picklist`] and [`Unlisted`] on the doc's `ScratchOrgInfoStatusValue`.

use busbar_sf_types::sobjects::{ListedTextError, ListedValue, Picklist, Unlisted};
use proptest::prelude::*;
use serde_json::json;

/// The closed enum `sf-typegen` emits for `ScratchOrgInfo.Status`, as the doc shows it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
enum Status {
    #[serde(rename = "New")]
    New,
    #[serde(rename = "Active")]
    Active,
}

impl ListedValue for Status {
    const LISTED: &'static [Self] = &[Self::New, Self::Active];

    fn as_str(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Active => "Active",
        }
    }
}

#[test]
fn the_closed_enum_reads_only_listed_text() {
    for value in Status::LISTED {
        let text = value.as_str();
        assert_eq!(Status::from_wire(text), Some(*value));
        assert_eq!(
            serde_json::from_value::<Status>(json!(text)).ok(),
            Some(*value)
        );
        assert_eq!(serde_json::to_value(value).expect("writes"), json!(text));
    }
    for unlisted in ["Frozen", "active", "", " New"] {
        assert_eq!(Status::from_wire(unlisted), None, "{unlisted:?}");
        assert!(serde_json::from_value::<Status>(json!(unlisted)).is_err());
    }
}

#[test]
fn a_listed_text_always_reads_as_the_listed_value() {
    for value in Status::LISTED {
        let read: Picklist<Status> = serde_json::from_value(json!(value.as_str())).expect("reads");
        assert_eq!(read, Picklist::Listed(*value));
        assert_eq!(read.listed(), Some(*value));
        assert_eq!(Picklist::<Status>::from_wire(value.as_str()), read);
        assert_eq!(Picklist::from(*value), read);
        assert_eq!(read.as_str(), value.as_str());
    }
}

#[test]
fn unlisted_never_holds_a_listed_text() {
    for value in Status::LISTED {
        assert_eq!(
            Unlisted::<Status>::try_from(value.as_str().to_owned()),
            Err(ListedTextError)
        );
        assert!(serde_json::from_value::<Unlisted<Status>>(json!(value.as_str())).is_err());
    }
    let frozen = Unlisted::<Status>::try_from("Frozen".to_owned()).expect("unlisted");
    assert_eq!(frozen.as_str(), "Frozen");
    assert_eq!(String::from(frozen), "Frozen");
    assert!(!ListedTextError.to_string().contains("Active"));
}

#[test]
fn a_picklist_is_read_from_text_only() {
    for refused in [json!(1), json!(null), json!(["Active"]), json!(true)] {
        assert!(
            serde_json::from_value::<Picklist<Status>>(refused.clone()).is_err(),
            "{refused}"
        );
    }
}

proptest! {
    #[test]
    fn any_text_reads_never_fails_and_writes_back_unchanged(text in "\\PC{0,12}") {
        let read: Picklist<Status> = serde_json::from_value(json!(text))
            .map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(read.as_str(), text.as_str());
        prop_assert_eq!(serde_json::to_value(&read).map_err(|e| TestCaseError::fail(format!("{e}")))?, json!(text));
        prop_assert_eq!(read.listed(), Status::from_wire(&text));
        prop_assert_eq!(&read, &Picklist::<Status>::from_wire(&text));
        // Equal exactly when the wire texts are.
        let other = Picklist::<Status>::from_wire("Active");
        prop_assert_eq!(read == other, text == "Active");
    }
}

#[cfg(feature = "schemars")]
#[test]
fn the_schemas_are_the_closed_list_and_listed_or_any_text() {
    let closed = serde_json::to_value(schemars::schema_for!(Status)).expect("serializes");
    assert_eq!(closed["type"], "string", "{closed}");
    assert_eq!(closed["enum"], json!(["New", "Active"]), "{closed}");

    let open = serde_json::to_value(schemars::schema_for!(Picklist<Status>)).expect("serializes");
    let branches = open["anyOf"].as_array().expect("anyOf").clone();
    assert_eq!(branches.len(), 2, "{open}");
    let resolve = |branch: &serde_json::Value| match branch["$ref"].as_str() {
        Some(pointer) => open
            .pointer(pointer.trim_start_matches('#'))
            .cloned()
            .unwrap_or_default(),
        None => branch.clone(),
    };
    let listed = resolve(&branches[0]);
    assert_eq!(listed["enum"], json!(["New", "Active"]), "{open}");
    let text = resolve(&branches[1]);
    assert_eq!(text["type"], "string", "{open}");
    assert!(
        text.get("enum").is_none() && text.get("pattern").is_none(),
        "{open}"
    );
    for valid in ["Active", "Frozen"] {
        let validator = jsonschema::validator_for(&open).expect("a schema");
        assert!(validator.is_valid(&json!(valid)));
        assert!(!validator.is_valid(&json!(3)));
    }
}
