//! Generation of typed sObject records from Salesforce describe files.
//!
//! The input is one describe JSON file per object, as `GET /sobjects/<name>/describe` (REST)
//! or `GET /tooling/sobjects/<name>/describe` (Tooling) returns it. The flow:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. filter a raw describe | [`filter`] | a [`FilteredDescribe`]: only the members the generator reads, standard schema only, or a [`FilterError`] |
//! | 2. commit it | `sf-typegen/describe/{rest,tooling}/<Name>.json` | small files with nothing org-specific in them |
//! | 3. generate | [`SObjectGeneration`] | one module and one feature per object in `busbar-sf-types` (or in the user's crate) |
//! | 4. compare snapshots | [`SObjectChanges`] | the changes report for a newer describe |
//!
//! [`SOBJECTS`](crate::categories::SOBJECTS) lists the objects `busbar-sf-types` ships, each
//! with a reason. [`SECRET_FIELDS`] names the fields whose values grant access, and
//! [`ORG_VALUED_PICKLISTS`] the picklists whose values are the org's own. [`DescribeFieldType`]
//! maps each describe type to the Rust type a record holds it in. [`SObjectCommand`] is the
//! `sobject_records` command and [`generate_records`] its `build.rs` form: the way to generate
//! records of any other object from one's own org's describe.
//!
//! This module does not depend on `busbar-sf-types`, so a generated crate that does not
//! compile never stops the generator from building. [`SObjectApi`] and [`DescribeFieldType`]
//! mirror `busbar_sf_types::sobjects::{SObjectApi, FieldType}`, and a test keeps them equal.

mod build_script;
mod changes;
mod command;
pub(crate) mod declared_record;
mod describe;
mod describe_field_type;
mod filter;
mod generation;
mod org_valued_picklists;
mod record_module;
mod secret_fields;
mod sobject_name;
mod stated_list;
mod tooling_conflicts;
mod value_type_fields;

pub use build_script::generate_records;
pub use changes::{
    Compatibility, FieldChange, FieldFlag, NewFieldRole, ObjectChanges, SObjectChanges,
};
pub use command::{CommandError, SObjectCommand};
pub use describe::{
    DescribeChildRelationship, DescribeField, DescribePicklistValue, DescribeSObject, SObjectApi,
};
pub use describe_field_type::{DescribeFieldType, Equality, RustType};
pub use filter::{filter, DroppedMembers, FilterError, FilteredDescribe, ParseErrorCategory};
pub(crate) use generation::{committed_api_version, committed_declared_describes, declared_items};
pub use generation::{
    GeneratedObject, SObjectGeneration, SObjectGenerationError, SObjectOutput, SObjectTarget,
};
pub use org_valued_picklists::{OrgValuedPicklist, ORG_VALUED_PICKLISTS};
pub use secret_fields::{SecretField, SecretSource, SECRET_FIELDS};
pub use sobject_name::{
    DescribeTypeName, ParseDescribeTypeNameError, ParseSObjectNameError, SObjectName,
    DESCRIBE_TYPE_NAME_MAX_LEN, SOBJECT_NAME_MAX_LEN,
};
pub use stated_list::{InapplicableReason, StatedList};
pub use tooling_conflicts::{tooling_conflicts, ConflictKind, ToolingConflict};
pub use value_type_fields::{
    RuleSource, ValueType, ValueTypeField, ValueTypeScope, VALUE_TYPE_FIELDS,
};
