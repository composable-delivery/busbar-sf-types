//! The describe JSON, typed: only the members the generator reads.
//!
//! None of these types sets `deny_unknown_fields`. A describe grows with every Salesforce
//! release, and a member the generator does not read, such as `urls`, `recordTypeInfos` or a
//! field's `label`, is skipped on read. Writing a [`DescribeSObject`] back therefore writes
//! only what it holds, which is how [`filter`](super::filter) drops the rest.

use serde::{Deserialize, Serialize};

use super::DescribeFieldType;

/// The Salesforce API whose describe a file is, and where the object's records live.
///
/// It mirrors `busbar_sf_types::sobjects::SObjectApi`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SObjectApi {
    /// The REST API, `/sobjects/<name>/describe`; committed under `describe/rest/`.
    Rest,
    /// The Tooling API, `/tooling/sobjects/<name>/describe`; committed under
    /// `describe/tooling/`.
    Tooling,
}

/// The describe of one object (the `DescribeSObjectResult` of the REST and Tooling APIs).
///
/// # Examples
///
/// ```
/// use sf_typegen::sobjects::DescribeSObject;
///
/// let describe: DescribeSObject = serde_json::from_str(
///     r#"{"name": "PermissionSetAssignment", "keyPrefix": "0Pa", "custom": false,
///         "createable": true, "updateable": true, "deletable": true, "queryable": true,
///         "retrieveable": true, "searchable": false, "triggerable": false,
///         "undeletable": false, "replicateable": false, "fields": [], "childRelationships": [],
///         "urls": {"sobject": "/services/data/v68.0/sobjects/PermissionSetAssignment"}}"#,
/// )?;
/// assert_eq!(describe.name, "PermissionSetAssignment");
/// assert!(!serde_json::to_string(&describe)?.contains("urls"));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescribeSObject {
    /// The object's API name.
    pub name: String,
    /// The first three characters of its record IDs, if its records have IDs.
    #[serde(default)]
    pub key_prefix: Option<String>,
    /// Whether the object is custom; the filter refuses one that is.
    pub custom: bool,
    /// Whether a record can be created.
    pub createable: bool,
    /// Whether a record can be updated.
    pub updateable: bool,
    /// Whether a record can be deleted.
    pub deletable: bool,
    /// Whether the object can be queried.
    pub queryable: bool,
    /// Whether a record can be read by ID.
    pub retrieveable: bool,
    /// Whether the object can be searched.
    pub searchable: bool,
    /// Whether an Apex trigger can be defined on it.
    pub triggerable: bool,
    /// Whether a deleted record can be restored.
    pub undeletable: bool,
    /// Whether its changes can be replicated.
    pub replicateable: bool,
    /// The kind of associated object it is, such as `History`.
    #[serde(default)]
    pub associate_entity_type: Option<String>,
    /// The object it is associated with.
    #[serde(default)]
    pub associate_parent_entity: Option<String>,
    /// Its fields, in describe order.
    pub fields: Vec<DescribeField>,
    /// Its child relationships.
    pub child_relationships: Vec<DescribeChildRelationship>,
}

/// One field of a describe (a `Field` of the REST and Tooling APIs).
///
/// Every member is the describe member of the same name in camel case; each is documented on
/// `busbar_sf_types::sobjects::SObjectFieldDescriptor`. The describe's `defaultValue`,
/// `label`, `inlineHelpText` and `calculatedFormula` are not read: a default or a label can
/// be the org's own, and the generated types do not need them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescribeField {
    /// `name`.
    pub name: String,
    /// `type`.
    #[serde(rename = "type")]
    pub field_type: DescribeFieldType,
    /// `soapType`.
    pub soap_type: String,
    /// `extraTypeInfo`.
    #[serde(default)]
    pub extra_type_info: Option<String>,
    /// `custom`; the filter drops a field that is.
    pub custom: bool,
    /// `nillable`.
    pub nillable: bool,
    /// `createable`.
    pub createable: bool,
    /// `updateable`.
    pub updateable: bool,
    /// `defaultedOnCreate`.
    pub defaulted_on_create: bool,
    /// `filterable`.
    pub filterable: bool,
    /// `sortable`.
    pub sortable: bool,
    /// `groupable`.
    pub groupable: bool,
    /// `unique`.
    pub unique: bool,
    /// `externalId`.
    pub external_id: bool,
    /// `idLookup`.
    pub id_lookup: bool,
    /// `calculated`.
    pub calculated: bool,
    /// `encrypted`.
    #[serde(default)]
    pub encrypted: bool,
    /// `length`.
    pub length: u32,
    /// `byteLength`.
    pub byte_length: u32,
    /// `precision`.
    pub precision: u32,
    /// `scale`.
    pub scale: u32,
    /// `digits`.
    pub digits: u32,
    /// `referenceTo`.
    #[serde(default)]
    pub reference_to: Vec<String>,
    /// `relationshipName`.
    #[serde(default)]
    pub relationship_name: Option<String>,
    /// `polymorphicForeignKey`.
    #[serde(default)]
    pub polymorphic_foreign_key: bool,
    /// `cascadeDelete`.
    #[serde(default)]
    pub cascade_delete: bool,
    /// `restrictedDelete`.
    #[serde(default)]
    pub restricted_delete: bool,
    /// `compoundFieldName`.
    #[serde(default)]
    pub compound_field_name: Option<String>,
    /// `restrictedPicklist`.
    #[serde(default)]
    pub restricted_picklist: bool,
    /// `picklistValues`; emptied by the filter for an unrestricted picklist and for one in
    /// [`ORG_VALUED_PICKLISTS`](super::ORG_VALUED_PICKLISTS).
    #[serde(default)]
    pub picklist_values: Vec<DescribePicklistValue>,
}

/// One value of a picklist (a `PicklistEntry`): only its wire text is read.
///
/// Its `label` is translated into the describing user's language and its `active` flag is
/// the org's choice, so neither is read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DescribePicklistValue {
    /// `value`: the text the API reads and writes.
    pub value: String,
}

/// One child relationship of a describe (a `ChildRelationship`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescribeChildRelationship {
    /// `relationshipName`; a relationship without one is dropped by the filter.
    #[serde(default)]
    pub relationship_name: Option<String>,
    /// `childSObject`.
    #[serde(rename = "childSObject")]
    pub child_sobject: String,
    /// `field`.
    pub field: String,
    /// `cascadeDelete`.
    pub cascade_delete: bool,
    /// `restrictedDelete`.
    #[serde(default)]
    pub restricted_delete: bool,
}
