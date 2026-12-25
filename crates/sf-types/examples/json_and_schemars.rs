//! Takes a retrieved `PermissionSet` from XML to JSON and back, then builds an MCP-style tool
//! definition from the type's JSON Schema and checks proposed arguments with it.
//!
//! ```text
//! cargo run -p busbar-sf-types --example json_and_schemars --features schemars,permissions
//! ```
//!
//! The schema is looser than the reader: it states no `additionalProperties`, so it admits a
//! key that the type does not declare and that deserialization refuses. Deserialize what has
//! validated; do not treat validation as the last check.
//!
//! The input documents come from `tests/fixtures`, a git submodule that the published package
//! does not hold, so the example runs only in a checkout of the repository with the submodule.

use busbar_sf_types::metadata::permissions::PermissionSet;
use busbar_sf_types::schema_registry::schema_for_type;
use busbar_sf_types::traits::XmlSerializable;
use serde_json::json;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/retrieved/68.0/permissionsets");
    let mut files = std::fs::read_dir(&directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    files.sort();
    assert!(
        !files.is_empty(),
        "no permission set in {}",
        directory.display()
    );

    for file in &files {
        let xml = std::fs::read_to_string(file)?;

        // region: xml-to-json
        let read = PermissionSet::from_metadata_xml(&xml)?;
        // The keys of the JSON are the element names of the XML.
        let json = serde_json::to_string(&read)?;
        let from_json: PermissionSet = serde_json::from_str(&json)?;
        assert_eq!(from_json, read);
        // endregion

        // region: json-to-xml
        let written = from_json.to_metadata_xml()?;
        assert_eq!(PermissionSet::from_metadata_xml(&written)?, read);
        // endregion
    }
    println!(
        "{} permission sets went XML -> JSON -> XML with equal values",
        files.len()
    );

    // region: tool-definition
    let schema = schema_for_type("PermissionSet").expect("`permissions` is enabled");
    let validator = jsonschema::validator_for(&schema)?;
    let tool = json!({
        "name": "draft_permission_set",
        "description": "Draft a Salesforce permission set.",
        "inputSchema": schema,
    });
    assert_eq!(tool["inputSchema"]["type"], "object");
    // endregion
    println!(
        "tool `{}`: a schema of {} bytes",
        tool["name"].as_str().unwrap_or_default(),
        serde_json::to_string(&tool["inputSchema"])?.len()
    );

    // region: validate-arguments
    let proposed = json!({
        "label": "Case Reader",
        "objectPermissions": [{"object": "Case", "allowRead": true}],
        "tabSettings": [{"tab": "standard-Case", "visibility": "Visible"}]
    });
    assert!(validator.is_valid(&proposed));
    let permission_set: PermissionSet = serde_json::from_value(proposed.clone())?;
    let xml = permission_set.to_metadata_xml()?;
    assert!(xml.contains("<object>Case</object>"));

    // A value that the enum does not declare: the schema and the reader both refuse it.
    let mut wrong_value = proposed.clone();
    wrong_value["tabSettings"][0]["visibility"] = json!("Always");
    assert!(!validator.is_valid(&wrong_value));
    assert!(serde_json::from_value::<PermissionSet>(wrong_value).is_err());
    // endregion
    println!(
        "proposed arguments validate and write {} bytes of XML",
        xml.len()
    );

    // region: undeclared-key
    // An invented key: the schema admits it, and the reader refuses it.
    let mut invented = proposed;
    invented["sharingType"] = json!("Private");
    assert!(validator.is_valid(&invented));
    let error = serde_json::from_value::<PermissionSet>(invented)
        .expect_err("the reader refuses an undeclared key");
    assert!(error.to_string().contains("sharingType"));
    // endregion
    println!("undeclared key: the schema admits it; the reader says: {error}");

    // region: no-schema
    // `None` does not say why. `ApexClass` has no schema here because `apex` is off, and
    // the registry holds no sObject record, whatever its feature.
    assert!(schema_for_type("ApexClass").is_none());
    assert!(schema_for_type("PermissionSetAssignment").is_none());
    assert!(schema_for_type("PermisionSet").is_none());
    // endregion
    Ok(())
}
