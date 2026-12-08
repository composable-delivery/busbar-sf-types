//! Typed records of standard Salesforce objects (sObjects), generated from their describe.
//!
//! Each listed object is one module behind its own Cargo feature, `sobject-<kebab name>`,
//! such as `sobject-permission-set-assignment` for the module `permission_set_assignment`. The
//! facts of each object are those of a describe of the object, which [`SnapshotSource`] names
//! (the snapshot). The module holds:
//!
//! | Item | What it is |
//! |---|---|
//! | `<Object>` | The record: every field an `Option`, read from the server. It implements [`Record`] |
//! | `New<Object>` | **Only for an object the snapshot describes as `createable`**: the fields createable in the snapshot, secrets left out; a field that must be given is not an `Option`. It implements [`NewRecord`]. `Organization` and `SubscriberPackageVersion` have none: a body that can never be sent has no type |
//! | `<Object>Field` | One variant per field, implementing [`RecordField`]; its [`descriptor`](RecordField::descriptor) states the field's facts |
//! | `<Object><Field>Value` | One closed enum per restricted picklist field, implementing [`ListedValue`], unless the object's type of [the declarations](crate#terms) already has the enum (see [below](#one-type-per-salesforce-object)). A `New<Object>` field holds it; a record field holds a [`Picklist`] of it |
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
//! [`values`](crate::values), such as `NewScratchOrgInfo.org_name: OrgName`.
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
//! `PackageInstallRequest` and `SubscriberPackageVersion` are also types of
//! [the declarations](crate#terms), in `packaging::packages` (feature `packaging`). Each is
//! **one** Rust type: `sobjects::package_install_request::PackageInstallRequest` is that
//! struct, re-exported, and so is `<Object>WithoutSecrets`. The type implements both
//! [`Described`](crate::descriptor::Described) (a
//! [`TypeDescriptor`](crate::descriptor::TypeDescriptor)) and [`Record`] (an
//! [`SObjectDescriptor`]), and `<Object>Field` and `New<Object>` are in the record module.
//!
//! The other records of this module are not types of the declarations and have an
//! [`SObjectDescriptor`] only.
//!
//! # A record and a metadata type of one name
//!
//! A record is under `sobjects::` and a metadata type at the crate root, so a program that
//! wants both of the name `PermissionSet` names one by its module:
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
//! when Salesforce's documentation says its value grants access;
//! [`SObjectFieldDescriptor::secret`] states which.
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
