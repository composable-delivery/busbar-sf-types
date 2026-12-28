Rust types for Salesforce metadata: the documents of the Metadata API, org settings,
packaging records and a few standard objects, with the facts about each type as data.

The metadata types are generated from the TypeScript declarations Salesforce publishes in
the npm packages `@salesforce/types` and `@salesforce/packaging`, for the API version
[`API_VERSION`]. The standard-object records are generated from an org's describe of each
object. The types hold data and convert it; the crate has no HTTP client and calls no API.

# Reading and writing a metadata document

A metadata type reads the XML document of a component and writes one. The functions are
those of [`XmlSerializable`](traits::XmlSerializable), which every type that is a document
implements.

```
# #[cfg(feature = "apex")] {
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::traits::XmlSerializable;

let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
</ApexClass>"#;

let mut class = ApexClass::from_metadata_xml(xml)?;
assert_eq!(class.status, Some(ApexCodeUnitStatus::Active));

class.status = Some(ApexCodeUnitStatus::Inactive);
let written = class.to_metadata_xml()?;
assert!(written.contains("<status>Inactive</status>"));
assert!(written.contains("<apiVersion>66.0</apiVersion>"));
# }
# Ok::<(), busbar_sf_types::traits::XmlError>(())
```

A read into a type refuses a document that holds an element or an enum value the type does
not declare, or `xsi:nil` on an element whose field needs a value: the
[`XmlError`](traits::XmlError) lists the path of each. The functions of [`descriptor`] list
the same findings without reading the document.

Strict reads are deliberate, and there is no lenient mode. Retrieve at an API version the types support, 66.0 to 68.0; orgs on newer releases still serve those versions.

A typed write is a new document: it does not keep the order of the elements, the comments
or the empty elements of the text that was read. To change a document and keep the rest of
it as written, hold it as a [`Document`](document::Document), which accepts any well-formed
document and makes the same checks when a type is read from it:

```
# #[cfg(feature = "apex")] {
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::apex::ApexClass;

let xml = "<?xml version=\"1.0\"?>\n<ApexClass xmlns=\"http://soap.sforce.com/2006/04/metadata\">\n\
    <status>Active</status>\n    <apiVersion>66.0</apiVersion>\n</ApexClass>\n";

let mut document = Document::parse(xml)?;
let mut class: ApexClass = document.read()?;
class.api_version = "67.0".parse().expect("a decimal");
document.update(&class)?;
assert_eq!(document.to_xml(), xml.replace("66.0", "67.0"));
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

When the type of a document is known only as text, such as the name of the directory a file
was found in, the `dyn-component` feature parses it by name; `dyn_component` is the module.
The `registry` feature gives the directory, file suffix and child types of each metadata
type; `registry` is the module. The `canonical` feature reads a document against its type in
a canonical form and gives the BLAKE3 digests that two copies of one component share however
each is formatted; `canonical` is the module.

# Modules

| Module | Holds | Compiled with |
|---|---|---|
| [`metadata`] | The types of the Metadata API, one module for each category, such as `metadata::apex` | the feature named for the category, such as `apex` |
| [`settings`] | Org settings types, and the `settings` object of a scratch org definition | `settings`, `scratch-org-settings` |
| [`packaging`] | Tooling API records and requests of packaging | `packaging` |
| [`cross_category`] | One module for each type whose contents span categories | the features of the categories it spans |
| `common` | The types that two or more categories use | `common`, a default feature that every category feature enables |
| [`traits`], [`component`] | The traits the generated types implement: reading and writing XML and JSON, and a component's name, root element and `api_name()`; its directory and suffix are in `registry` | always |
| [`document`] | [`Document`](document::Document), a metadata document held as a lossless tree, and the limits a text is read under | always |
| `dyn_component` | Parsing, checking and updating a document as the type a string names | `dyn-component` |
| [`descriptor`] | The name, kind, module, feature and fields of each generated type as static data, the [`catalog`](descriptor::catalog) of all of them, the checks of a document against a type, and [`settings_types`](descriptor::settings_types), every generated settings type as a [`SettingsListing`](descriptor::SettingsListing) whatever features are enabled, with [`settings_type`](descriptor::settings_type) to find one by name | always; the API versions of a type, field or enum value with `api-versions`; the scratch org requirements of a component with `scratch-org-requirements`; the input that declared a type, field or enum value with `declaration-sources`; the page that documents a type with `documentation-links`; `OrgSupport`, the types an org's `describeMetadata` result and list of settings components declare, with `metadata_api` and `registry` |
| `registry` | The metadata types of Salesforce's source-deploy-retrieve registry: names, directories, suffixes, child types | `registry` |
| `canonical` | The canonical form of a document read against its type, its BLAKE3 digests, and the comparison of two documents by them | `canonical` |
| [`sobjects`] | Typed records of standard objects, and the facts of each field | the vocabulary always; each object with its `sobject-…` feature |
| [`values`] | Checked values, such as a user name or an org's origin | some always, the rest with `text-pattern` or `origin` |
| [`text`] | The types of a string field whose text is the name of an object, the path of a field or a formula | always |
| [`record_id`] | Record IDs and key prefixes | always |
| [`temporal_value`], `xsi_value`, [`declared_enum`] | The types of fields that hold a date or time, a value with an `xsi:type`, and the trait of every generated enum | `xsi_value` with the features of the types that hold one |
| `schema_registry` | The JSON Schema of each enabled type, by name | `schemars` |
| [`prelude`] | The traits and every enabled generated type, for a glob import | always |

Every generated type whose Rust name no other generated type has is also exported at the
crate root, so `busbar_sf_types::ApexClass` and `busbar_sf_types::metadata::apex::ApexClass`
are one type. A type that shares its name with a type of another module is named by its
module path only.

# Cargo features

The default feature is `common`. Nothing else is enabled by default, so a dependency names
the categories it uses:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "objects", "dyn-component"] }
```

| Feature | Enables |
|---|---|
| one for each category, such as `apex`, `objects`, `flows`, `permissions` | The module of that category under [`metadata`], and the features of the categories its types refer to. [`catalog().features()`](descriptor::Catalog::features) lists them, and each [`TypeDescriptor`](descriptor::TypeDescriptor) names its own |
| `settings`, `scratch-org-settings` | The org settings types an org with no added feature supports; every settings type and the typed `settings` object of a scratch org definition |
| `packaging` | The Tooling API records and requests of packaging |
| `all-types` | Every generated metadata, settings and packaging type category; no capability feature |
| `all-sobjects` | The ten `sobject-…` record features |
| `full` | Every feature of the crate |
| `dyn-component` | `dyn_component`. It instantiates a deserializer for every enabled document type |
| `registry` | `registry` |
| `canonical` | `canonical`, and the `blake3` crate it hashes with |
| `builders` | A `with_<field>` setter for each field of every generated struct except the records of `sobjects`. `new` takes the required fields other than `bool`, in declaration order, and exists for a struct with at most seven of them; a required `bool` starts `false`. A setter of a list or map adds to it |
| `api-versions` | The API versions in which an org is known to declare a type, a field or an enum value, the constant `SUPPORTED_API_VERSIONS`, and the checks of a document as the API version its package states |
| `scratch-org-requirements` | The scratch org features and settings that Salesforce's Metadata Coverage Report names for a Metadata API component, and the types an org with no added feature supports: `TypeDescriptor::scratch_org_requirement` and `ScratchOrgRequirements` in [`descriptor`]; a folder type states the requirement of the type it holds |
| `declaration-sources` | The input of the generator that declared a type, a field or an enum value, and each input that revised a field: `TypeDescriptor::declared_by`, `TypeDescriptor::field_declaration`, `TypeDescriptor::value_declared_by` and `declaration_inputs` in [`descriptor`] |
| `documentation-links` | The URL of the page of the Metadata API Developer Guide that documents a metadata type: `TypeDescriptor::documentation_url`, `documentation_page_url` and `documentation_guide_title` in [`descriptor`]; with `registry`, also `RegisteredType::documentation_url` |
| `metadata_api` | The Metadata API's own result types; with `registry`, also `OrgSupport` and `Support` in [`descriptor`] |
| `schemars` | [`schemars::JsonSchema`](https://docs.rs/schemars) on the generated types, but not on the two records that hold a secret, `PackageInstallRequest` and `ScratchOrgInfo`, and `schema_registry`, whose `schema_for_type` returns the schema of an enabled metadata, settings or packaging type that a string names. It has none for a record that only `sobjects` declares, whose schema `schemars::schema_for!` derives, and a name such as `ApexClass` gives the metadata type's schema, not the record's. Nor has it one for a `…WithoutSecrets` type. The documentation on docs.rs is built without this feature, because deriving a schema for every type takes the build past the memory docs.rs allows |
| `text-pattern`, `origin` | The checked values of [`values`] that need the `regex`, `url` and `http` crates |
| `sobject-…`, such as `sobject-user` | The typed record of one standard object in [`sobjects`] |
| `deployments`, `package-dev`, `org-shape`, `metadata-etl` and the other bundles | A set of features for one kind of work; `Cargo.toml` lists what each enables |

Three features name groups:

- `all-types`: every generated metadata, settings and packaging type category. It enables no capability feature.
- `all-sobjects`: the ten `sobject-…` record features.
- `full`: every feature of the crate: `all-types`, `all-sobjects`, every capability feature (`api-versions`, `builders`, `canonical`, `declaration-sources`, `documentation-links`, `dyn-component`, `origin`, `registry`, `schemars`, `scratch-org-requirements`, `text-pattern`) and every use-case bundle.

Enable the categories a program uses. Most programs that need every type want `all-types` plus the capabilities they use. `full` is the most expensive build, mostly because of `schemars`. In one measurement of `cargo check` of the library (dev profile, dependencies partly built, a 12-core Mac with 64 GB of memory), `full` took 93 s and 7.9 GB of peak memory, and `all-types` took 45 s and 3.9 GB.

# Descriptions of the types

Every type generated from the declarations implements
[`Described`](descriptor::Described), whose descriptor states the type's Salesforce name, its
kind, its module and feature, and each field's wire name, type and whether it is required.
[`catalog`](descriptor::catalog) lists the descriptors of the enabled types. Each list field
also states its [`ListSemantics`](descriptor::ListSemantics): a set identified by a key, an
ordered list, or unclassified where no source states which. A type that the
Metadata API Developer Guide documents on a page of its own links to that page from its
documentation here.

# Terms

- **The declarations** are the TypeScript declarations of `@salesforce/types` and
  `@salesforce/packaging` that the metadata types are generated from.
- **The registry** is `metadataRegistry.json` of Salesforce's
  [source-deploy-retrieve](https://github.com/forcedotcom/source-deploy-retrieve) library,
  which states the directory, suffix and file layout of each metadata type in a project.
- **A document type** is a generated type that is the root of a metadata file: a metadata
  component, a settings type, or a child type that source format writes as a file of its
  own, such as `CustomField`.
