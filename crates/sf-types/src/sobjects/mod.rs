//! Typed records of standard Salesforce objects (sObjects), generated from their describe.
//!
//! Each listed object is one module behind its own Cargo feature, `sobject-<kebab name>`,
//! such as `sobject-permission-set-assignment` for the module `permission_set_assignment`. The module
//! holds what `sf-typegen` emits for the object:
//!
//! | Item | What it is |
//! |---|---|
//! | `<Object>` | The record: every field an `Option`, read from the server. It implements [`Record`] |
//! | `New<Object>` | **Only for an object the snapshot describes as `createable`**: the fields createable in the snapshot, secrets left out; a field that must be given is not an `Option`. It implements [`NewRecord`]. `Organization` and `SubscriberPackageVersion` have none: a body that can never be sent is not generated |
//! | `<Object>Field` | One variant per field, implementing [`RecordField`]; its [`descriptor`](RecordField::descriptor) states the field's facts |
//! | `<Object><Field>Value` | One closed enum per restricted picklist field, implementing [`ListedValue`], unless the object's declared type already has the enum (see [below](#one-type-per-salesforce-object)). A `New<Object>` field holds it; a record field holds a [`Picklist`] of it |
//! | `references::<Relationship>` | One [`Reference`] per reference field and listed target, behind the target's feature |
//! | `children::<Relationship>` | One [`Children`] per named child relationship whose child is listed, behind the child's feature |
//! | `<Object>WithoutSecrets` | Every field but the secret ones, for an object that has a secret field |
//! | `<OBJECT>_SOBJECT_DESCRIPTOR` | The object's [`SObjectDescriptor`], also `<Object>::DESCRIPTOR` |
//!
//! [`catalog`] lists the descriptors of the objects compiled in. With no feature on, this
//! module compiles only its vocabulary: the traits, the descriptor types, [`FieldType`],
//! [`Address`], [`Location`], [`DateTime`] and [`TimeOfDay`]. Every capability fact is as
//! described in the [`SnapshotSource`], never a guarantee.
//!
//! A field whose platform rule is stricter than its describe type holds a checked type of
//! [`values`](crate::values), as `sf-typegen`'s `VALUE_TYPE_FIELDS` lists, such as
//! `NewScratchOrgInfo.org_name: OrgName`.
//!
//! # Relationships
//!
//! | From | To | Typed as | By name |
//! |---|---|---|---|
//! | `PermissionSetAssignment.PermissionSetId` | `PermissionSet` | `permission_set_assignment::references::PermissionSet` (with `sobject-permission-set`) | `relationship_name` `PermissionSet` |
//! | `PermissionSetAssignment.AssigneeId` | `User` | `permission_set_assignment::references::Assignee` (with `sobject-user`) | `Assignee` |
//! | `PermissionSet` children | `PermissionSetAssignment.PermissionSetId` | `permission_set::children::Assignments` (with `sobject-permission-set-assignment`) | [`ChildRelationship`] `Assignments` |
//! | `User.ProfileId` | `Profile` (not listed) | nothing | `reference_to` `["Profile"]`, `relationship_name` `Profile` |
//!
//! A relationship to a record whose feature is off is not typed, and nothing turns that
//! feature on; its names stay in the descriptor.
//!
//! # One type per Salesforce object
//!
//! Some objects are described by both of `sf-typegen`'s inputs: the Tooling describe and a
//! declared type, such as `PackageInstallRequest` and `SubscriberPackageVersion` in
//! `packaging::packages` (feature `packaging`). Such an object has **one** Rust
//! type, the declared one, and the describe adds its facts to it:
//!
//! | Question | Rule |
//! |---|---|
//! | Which objects | each `sf_typegen::categories::SOBJECTS` entry whose `declared_type` names a declared type; a metadata type that merely shares a name, such as the metadata `busbar_sf_types::PermissionSet`, is a different thing (a component, not a record) and stays a separate type |
//! | Who writes the struct | the declarations generator, in the declared module, reading the committed describe; its value enums and `<Object>WithoutSecrets` sit beside it; `<Object>WithoutSecrets` is written beside the struct in the declared module and re-exported from the record module, as the same single type |
//! | Who writes the rest | the sObject generator, in `sobjects::<module>`: `<Object>Field`, `New<Object>`, the descriptor static and `impl Record`, with `pub use` of the declared struct, so `sobjects::<module>::<Object>` is the same type |
//! | A field's type | the describe's, for every field it describes (scalars, `RecordId`, [`DateTime`], `Option`, `SecretString`); the declared struct for a `complexvalue` field; the declared enum for a restricted picklist whose declared values equal the describe's, else a generated value enum |
//! | A member only in the declaration | kept, such as `attributes` |
//! | A disagreement | recorded as an `sf_typegen::sobjects::ToolingConflict` in the generation report, and in the changes file when a public type changes |
//! | Features | the declared feature (`packaging`) holds the struct and pulls `secrecy`, because a secret is a `SecretString` under every feature; `sobject-<kebab> = ["packaging"]` holds the record items |
//! | Descriptors | the type implements both [`Described`](crate::descriptor::Described) (its `TypeDescriptor`) and [`Record`] (its `SObjectDescriptor`) |
//!
//! # Descriptor names
//!
//! Each descriptor is reached through its trait, `<T as Described>::DESCRIPTOR` or
//! `<R as Record>::DESCRIPTOR`. The statics behind them are named by family, so no two can
//! collide even in one module:
//!
//! | Family | Static | Visibility |
//! |---|---|---|
//! | declared type ([`TypeDescriptor`](crate::descriptor::TypeDescriptor)) | `<TYPE>_DESCRIPTOR`, unchanged | `pub(crate)` |
//! | sObject record ([`SObjectDescriptor`]) | `<OBJECT>_SOBJECT_DESCRIPTOR` | `pub` |
//!
//! A declared type whose screaming name ends in `_SOBJECT` would collide with a record's;
//! `sf-typegen` refuses that generation (`SObjectGenerationError::NameCollision`). Record
//! types live under `sobjects::` and metadata types at the crate root, so a user who wants
//! both names one by its module:
//!
//! ```
//! # #[cfg(all(feature = "permissions", feature = "sobject-permission-set"))] {
//! use busbar_sf_types::sobjects::permission_set::PermissionSet as PermissionSetRecord;
//! use busbar_sf_types::PermissionSet;
//!
//! let _metadata: Option<PermissionSet> = None;
//! let _record: Option<PermissionSetRecord> = None;
//! # }
//! ```
//!
//! # Facts only
//!
//! A descriptor states what Salesforce's describe of the object says, filtered to standard
//! schema: no custom or namespaced field, no record type, no URL and no label. What a field
//! means to a policy, such as whether it is personal data, is decided by the crate that
//! sends the request, from these facts.
//!
//! # A field that holds a secret
//!
//! A field whose value grants access, such as `ScratchOrgInfo.AuthCode`, is a
//! `secrecy::SecretString`. A record that holds one implements `Deserialize` and a redacted
//! `Debug`, and neither `Serialize` nor `JsonSchema`, so it cannot be written to a log or a
//! response by accident. Its `<Object>WithoutSecrets` holds every other field and is a full
//! serde value. A field is secret when its describe type is [`FieldType::EncryptedString`] or
//! when `sf-typegen` names it in its secret-field list; [`SObjectFieldDescriptor::secret`]
//! states which.
//!
//! No `New<Object>` type holds a secret. A createable secret field, such as
//! `PackageInstallRequest.Password`, is left out of it, its descriptor says
//! [`supplied_at_send`](SObjectFieldDescriptor::supplied_at_send), and
//! [`NewRecord::SUPPLIED_AT_SEND`] lists it: the crate that sends the create supplies the
//! value then. So every `New<Object>` type is a full serde value.
//!
//! # Examples
//!
//! The `PermissionSetAssignment` object, compiled with the `sobject-permission-set-assignment`
//! feature:
//!
//! ```
//! # #[cfg(feature = "sobject-permission-set-assignment")] {
//! use busbar_sf_types::sobjects::permission_set_assignment::{
//!     PermissionSetAssignment, PermissionSetAssignmentField,
//! };
//! use busbar_sf_types::sobjects::{Record, RecordField};
//!
//! let record: PermissionSetAssignment = serde_json::from_str(
//!     r#"{"attributes": {"type": "PermissionSetAssignment"}, "IsActive": true}"#,
//! )?;
//! assert_eq!(record.is_active, Some(true));
//! assert_eq!(PermissionSetAssignment::DESCRIPTOR.api_name, "PermissionSetAssignment");
//! assert_eq!(PermissionSetAssignmentField::AssigneeId.api_name(), "AssigneeId");
//! # }
//! # Ok::<(), serde_json::Error>(())
//! ```

mod address;
mod catalog;
mod child_relationship;
mod date_time;
mod field_descriptor;
mod field_type;
mod location;
mod object_table;
mod picklist;
mod record;
mod relationship;
mod sobject_descriptor;
mod time_of_day;

#[cfg(feature = "sobject-active-scratch-org")]
pub mod active_scratch_org;
#[cfg(feature = "sobject-apex-class")]
pub mod apex_class;
#[cfg(feature = "sobject-apex-trigger")]
pub mod apex_trigger;
#[cfg(feature = "sobject-organization")]
pub mod organization;
#[cfg(feature = "sobject-package-install-request")]
pub mod package_install_request;
#[cfg(feature = "sobject-permission-set")]
pub mod permission_set;
#[cfg(feature = "sobject-permission-set-assignment")]
pub mod permission_set_assignment;
#[cfg(feature = "sobject-scratch-org-info")]
pub mod scratch_org_info;
#[cfg(feature = "sobject-subscriber-package-version")]
pub mod subscriber_package_version;
#[cfg(feature = "sobject-user")]
pub mod user;

pub use address::Address;
pub use catalog::{catalog, SObjectCatalog, SnapshotSource};
pub use child_relationship::ChildRelationship;
pub use date_time::{DateTime, ParseDateTimeError, DATE_TIME_PATTERN};
pub use field_descriptor::SObjectFieldDescriptor;
pub use field_type::FieldType;
pub use location::Location;
pub use picklist::{ListedTextError, ListedValue, Picklist, Unlisted};
pub use record::{NewRecord, Record, RecordField};
pub use relationship::{Children, Reference};
pub use sobject_descriptor::{SObjectApi, SObjectDescriptor};
pub use time_of_day::{ParseTimeOfDayError, TimeOfDay, TIME_OF_DAY_PATTERN};
