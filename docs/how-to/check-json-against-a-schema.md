---
title: Check JSON against the schema of a metadata type
description: Convert components to JSON and back, and give a tool or an agent the JSON Schema of a metadata type.
---

# Check JSON against the schema of a metadata type

Every metadata, settings and packaging type reads and writes JSON with serde, whose keys are the element names of the XML. With the `schemars` feature, `schema_registry::schema_for_type` returns the JSON Schema of a type from its name, for a form, a tool definition or a program that is not written in Rust.

## Enable the features

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["permissions", "schemars"] }
serde_json = "1"
# To check JSON against a schema in your program.
jsonschema = { version = "0.67", default-features = false }
```

JSON needs no feature beyond that of the type. `schemars` derives a schema for every enabled type and makes the build larger, so enable only the categories you use. The documentation on docs.rs is built without it and does not show `schema_registry`.

## Convert a component to JSON and back

<!-- example: crates/sf-types/examples/json_and_schemars.rs#xml-to-json -->
```rust ignore
let read = PermissionSet::from_metadata_xml(&xml)?;
// The keys of the JSON are the element names of the XML.
let json = serde_json::to_string(&read)?;
let from_json: PermissionSet = serde_json::from_str(&json)?;
assert_eq!(from_json, read);
```

<!-- example: crates/sf-types/examples/json_and_schemars.rs#json-to-xml -->
```rust ignore
let written = from_json.to_metadata_xml()?;
assert_eq!(PermissionSet::from_metadata_xml(&written)?, read);
```

The value survives; the text does not. A typed write is a new XML document, without the comments or the element order of the one that was read. To edit a file in place, see [Change a document and keep the rest of it](./change-a-document.md). A decimal, such as `apiVersion`, is a string in JSON.

The types are those of API version 68.0. A read refuses an element, key or enum value they do not declare, so retrieve at a supported API version, 66.0 to 68.0.

## Describe a tool's input with the schema

<!-- example: crates/sf-types/examples/json_and_schemars.rs#tool-definition -->
```rust ignore
let schema = schema_for_type("PermissionSet").expect("`permissions` is enabled");
let validator = jsonschema::validator_for(&schema)?;
let tool = json!({
    "name": "draft_permission_set",
    "description": "Draft a Salesforce permission set.",
    "inputSchema": schema,
});
assert_eq!(tool["inputSchema"]["type"], "object");
```

The shape of the `tool` object is that of a Model Context Protocol tool. The crate implements no protocol. Check the limits of your model provider on schema size and on the JSON Schema keywords it supports; they were not tested here.

## Check what a model proposes

<!-- example: crates/sf-types/examples/json_and_schemars.rs#validate-arguments -->
```rust ignore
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
```

## Deserialize after you validate

The schema of a struct states `additionalProperties: false`, so it refuses a key the type does not declare, as the reader does:

<!-- example: crates/sf-types/examples/json_and_schemars.rs#undeclared-key -->
```rust ignore
// An invented key: the schema and the reader both refuse it.
let mut invented = proposed;
invented["sharingType"] = json!("Private");
assert!(!validator.is_valid(&invented));
let error = serde_json::from_value::<PermissionSet>(invented)
    .expect_err("the reader refuses an undeclared key");
assert!(error.to_string().contains("sharingType"));
```

A schema does not state every rule of the reader. Treat validation as an early check and `serde_json::from_value` as the one that decides. Neither says that an org will accept the component: names of objects, fields and tabs are not looked up.

## Know which names have a schema

<!-- example: crates/sf-types/examples/json_and_schemars.rs#no-schema -->
```rust ignore
// `None` does not say why. `ApexClass` has no schema when `apex` is off, and the
// registry holds no sObject record, whatever its feature.
if !cfg!(feature = "apex") {
    assert!(schema_for_type("ApexClass").is_none());
}
assert!(schema_for_type("PermissionSetAssignment").is_none());
assert!(schema_for_type("PermisionSet").is_none());
```

`schema_for_type` returns `None` in each of these cases:

- no type has the name;
- the feature of the type is off;
- the name is one that only an sObject record has, or that of a `…WithoutSecrets` type;
- the type is `PackageInstallRequest`, which holds a secret.

A name that a record and a metadata type share, such as `ApexClass`, `ApexTrigger` or `PermissionSet`, gives the schema of the metadata type when its feature is on, never that of the record.

For an sObject record that derives `JsonSchema`, call `schemars::schema_for!` from your own dependency on `schemars` 1.

## Write schema files

The binary `schema-gen` of this repository writes one `<Name>.json` for each enabled type that has a schema, and an `index.json` of the names:

```bash
cargo run -p busbar-sf-types --bin schema-gen --features schemars,permissions -- schemas
```

## Run the example

The code of this page is the example `json_and_schemars`. It reads retrieved permission sets from the test fixtures, a git submodule, so run it in a checkout that has the submodule:

```bash
cargo run -p busbar-sf-types --example json_and_schemars --features schemars,permissions
```
