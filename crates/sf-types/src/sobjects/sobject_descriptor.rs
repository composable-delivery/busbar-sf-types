//! [`SObjectDescriptor`] and [`SObjectApi`].

use serde::Serialize;

use super::{ChildRelationship, SObjectFieldDescriptor};
use crate::record_id::KeyPrefix;

/// The facts of one Salesforce object, from its describe, filtered to standard schema.
///
/// Each generated object module has one as a `static` named `<OBJECT>_SOBJECT_DESCRIPTOR`,
/// such as `permission_set_assignment::PERMISSION_SET_ASSIGNMENT_SOBJECT_DESCRIPTOR`, which
/// is also its record type's [`Record::DESCRIPTOR`](super::Record::DESCRIPTOR); see
/// [the naming rule](super#descriptor-names). Generated code builds it with
/// [`new`](Self::new) and the `with_` methods, in this crate and in a user's. Every member
/// is one describe member of the same name; the describe's labels, URLs, layouts and record
/// types are not kept.
///
/// # As described in the snapshot
///
/// The capability facts (`createable` to `replicateable`) are what the describe in the
/// [`SnapshotSource`](super::SnapshotSource) said. A describe answers for the user who ran
/// it as well as for the platform, so a fact is never a guarantee that an operation is
/// allowed or refused for another user or org: the server decides, and a crate that sends a
/// request still handles its refusal.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "sobject-permission-set-assignment")] {
/// use busbar_sf_types::record_id::KeyPrefix;
/// use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
/// use busbar_sf_types::sobjects::{Record, SObjectApi};
///
/// let object = PermissionSetAssignment::DESCRIPTOR;
/// assert_eq!(object.key_prefix, Some(KeyPrefix::from_static("0Pa")));
/// assert_eq!(object.api, SObjectApi::Rest);
/// assert!(object.createable && object.deletable);
/// assert_eq!(object.fields.len(), 8);
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct SObjectDescriptor {
    /// The object's API name, such as `PermissionSetAssignment` (describe `name`).
    pub api_name: &'static str,
    /// The name of the generated record type, such as `PermissionSetAssignment`.
    pub rust_name: &'static str,
    /// The path, inside the crate, of the module that holds the record type, such as
    /// `sobjects::permission_set_assignment`.
    pub module: &'static str,
    /// The Cargo feature that compiles the object in, such as
    /// `sobject-permission-set-assignment`.
    pub feature: &'static str,
    /// The API whose describe this is: the object's records are read and written there.
    pub api: SObjectApi,
    /// The first three characters of every record ID of the object (describe `keyPrefix`).
    ///
    /// It is `None` for an object whose records have no ID of their own, such as
    /// `AggregateResult`.
    pub key_prefix: Option<KeyPrefix>,
    /// Whether a record could be created, as described in the snapshot (describe
    /// `createable`). When `false` the module has no `New<Object>` type.
    pub createable: bool,
    /// Whether a record could be updated, as described in the snapshot (describe
    /// `updateable`).
    pub updateable: bool,
    /// Whether a record could be deleted, as described in the snapshot (describe
    /// `deletable`).
    pub deletable: bool,
    /// Whether the object could be named in a SOQL query, as described in the snapshot
    /// (describe `queryable`).
    pub queryable: bool,
    /// Whether a record could be read by ID, as described in the snapshot (describe
    /// `retrieveable`).
    pub retrieveable: bool,
    /// Whether the object could be named in a SOSL search, as described in the snapshot
    /// (describe `searchable`).
    pub searchable: bool,
    /// Whether an Apex trigger could be defined on the object, as described in the
    /// snapshot (describe `triggerable`).
    pub triggerable: bool,
    /// Whether a deleted record could be restored from the recycle bin, as described in the
    /// snapshot (describe `undeletable`).
    pub undeletable: bool,
    /// Whether the object's changes could be replicated with `getUpdated` and `getDeleted`,
    /// as described in the snapshot (describe `replicateable`).
    pub replicateable: bool,
    /// The kind of associated object this is, such as `History`, `Feed`, `Share` or
    /// `ChangeEvent` (describe `associateEntityType`); `None` for an object that is not
    /// associated with another.
    pub associate_entity_type: Option<&'static str>,
    /// The object this one is associated with, such as `Account` for `AccountHistory`
    /// (describe `associateParentEntity`).
    pub associate_parent_entity: Option<&'static str>,
    /// Every field, in the order the describe lists them.
    pub fields: &'static [SObjectFieldDescriptor],
    /// Every named child relationship, ordered by relationship name.
    ///
    /// A child relationship without a name cannot be followed in SOQL and is not kept.
    pub child_relationships: &'static [ChildRelationship],
}

/// Builds a descriptor in a `const` or `static`, the one way generated code makes one.
///
/// The struct is `#[non_exhaustive]`, so a crate other than this one cannot write it as a
/// literal (E0639). [`new`](Self::new) takes the facts every object has and sets the rest
/// to their empty value (`false`, `None`, `&[]`); one `with_<fact>` per other fact sets it.
/// A fact added later gets its own `with_` and an empty default, so code written against an
/// older crate still compiles. Records generated into a user's crate (`sf-typegen`'s
/// `SObjectTarget::DependentCrate`) and into this one both use it.
///
/// # Examples
///
/// This compiles as a separate crate, as a generated dependent crate does:
///
/// ```
/// use busbar_sf_types::record_id::KeyPrefix;
/// use busbar_sf_types::sobjects::{
///     ChildRelationship, FieldType, SObjectApi, SObjectDescriptor, SObjectFieldDescriptor,
/// };
///
/// static FIELDS: [SObjectFieldDescriptor; 1] = [SObjectFieldDescriptor::new(
///     "Id", "id", FieldType::Id, "tns:ID",
/// )
/// .with_filterable(true)];
/// static CHILDREN: [ChildRelationship; 1] =
///     [ChildRelationship::new("Lines", "InvoiceLine__c", "Invoice__c").with_cascade_delete(true)];
/// static INVOICE_SOBJECT_DESCRIPTOR: SObjectDescriptor = SObjectDescriptor::new(
///     "Invoice__c",
///     "Invoice",
///     "sobjects::invoice",
///     "sobject-invoice",
///     SObjectApi::Rest,
/// )
/// .with_key_prefix(KeyPrefix::from_static("a01"))
/// .with_createable(true)
/// .with_queryable(true)
/// .with_fields(&FIELDS)
/// .with_child_relationships(&CHILDREN);
///
/// assert!(INVOICE_SOBJECT_DESCRIPTOR.createable && !INVOICE_SOBJECT_DESCRIPTOR.updateable);
/// assert_eq!(INVOICE_SOBJECT_DESCRIPTOR.field("Id").map(|f| f.rust_name), Some("id"));
/// ```
impl SObjectDescriptor {
    /// Returns the descriptor of the object `api_name` of `api`, whose record type is
    /// `rust_name` in `module` behind `feature`, with every other fact empty.
    #[must_use]
    pub const fn new(
        api_name: &'static str,
        rust_name: &'static str,
        module: &'static str,
        feature: &'static str,
        api: SObjectApi,
    ) -> Self {
        Self {
            api_name,
            rust_name,
            module,
            feature,
            api,
            key_prefix: None,
            createable: false,
            updateable: false,
            deletable: false,
            queryable: false,
            retrieveable: false,
            searchable: false,
            triggerable: false,
            undeletable: false,
            replicateable: false,
            associate_entity_type: None,
            associate_parent_entity: None,
            fields: &[],
            child_relationships: &[],
        }
    }

    /// Sets [`key_prefix`](Self::key_prefix).
    #[must_use]
    pub const fn with_key_prefix(self, key_prefix: KeyPrefix) -> Self {
        Self {
            key_prefix: Some(key_prefix),
            ..self
        }
    }

    /// Sets [`createable`](Self::createable).
    #[must_use]
    pub const fn with_createable(self, createable: bool) -> Self {
        Self { createable, ..self }
    }

    /// Sets [`updateable`](Self::updateable).
    #[must_use]
    pub const fn with_updateable(self, updateable: bool) -> Self {
        Self { updateable, ..self }
    }

    /// Sets [`deletable`](Self::deletable).
    #[must_use]
    pub const fn with_deletable(self, deletable: bool) -> Self {
        Self { deletable, ..self }
    }

    /// Sets [`queryable`](Self::queryable).
    #[must_use]
    pub const fn with_queryable(self, queryable: bool) -> Self {
        Self { queryable, ..self }
    }

    /// Sets [`retrieveable`](Self::retrieveable).
    #[must_use]
    pub const fn with_retrieveable(self, retrieveable: bool) -> Self {
        Self {
            retrieveable,
            ..self
        }
    }

    /// Sets [`searchable`](Self::searchable).
    #[must_use]
    pub const fn with_searchable(self, searchable: bool) -> Self {
        Self { searchable, ..self }
    }

    /// Sets [`triggerable`](Self::triggerable).
    #[must_use]
    pub const fn with_triggerable(self, triggerable: bool) -> Self {
        Self {
            triggerable,
            ..self
        }
    }

    /// Sets [`undeletable`](Self::undeletable).
    #[must_use]
    pub const fn with_undeletable(self, undeletable: bool) -> Self {
        Self {
            undeletable,
            ..self
        }
    }

    /// Sets [`replicateable`](Self::replicateable).
    #[must_use]
    pub const fn with_replicateable(self, replicateable: bool) -> Self {
        Self {
            replicateable,
            ..self
        }
    }

    /// Sets [`associate_entity_type`](Self::associate_entity_type).
    #[must_use]
    pub const fn with_associate_entity_type(self, associate_entity_type: &'static str) -> Self {
        Self {
            associate_entity_type: Some(associate_entity_type),
            ..self
        }
    }

    /// Sets [`associate_parent_entity`](Self::associate_parent_entity).
    #[must_use]
    pub const fn with_associate_parent_entity(self, associate_parent_entity: &'static str) -> Self {
        Self {
            associate_parent_entity: Some(associate_parent_entity),
            ..self
        }
    }

    /// Sets [`fields`](Self::fields).
    #[must_use]
    pub const fn with_fields(self, fields: &'static [SObjectFieldDescriptor]) -> Self {
        Self { fields, ..self }
    }

    /// Sets [`child_relationships`](Self::child_relationships).
    #[must_use]
    pub const fn with_child_relationships(
        self,
        child_relationships: &'static [ChildRelationship],
    ) -> Self {
        Self {
            child_relationships,
            ..self
        }
    }
}

impl SObjectDescriptor {
    /// Returns the field whose API name is `api_name`, compared exactly, or `None`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # #[cfg(feature = "sobject-permission-set-assignment")] {
    /// use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
    /// use busbar_sf_types::sobjects::Record;
    ///
    /// let field = PermissionSetAssignment::DESCRIPTOR.field("ExpirationDate");
    /// assert!(field.is_some_and(|field| field.updateable));
    /// # }
    /// ```
    #[must_use]
    pub fn field(&self, api_name: &str) -> Option<&'static SObjectFieldDescriptor> {
        self.fields.iter().find(|field| field.api_name == api_name)
    }

    /// Returns the child relationship named `relationship_name`, compared exactly, or `None`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # #[cfg(feature = "sobject-permission-set-assignment")] {
    /// use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
    /// use busbar_sf_types::sobjects::Record;
    ///
    /// assert!(PermissionSetAssignment::DESCRIPTOR
    ///     .child_relationship("Assignments")
    ///     .is_none());
    /// # }
    /// ```
    #[must_use]
    pub fn child_relationship(
        &self,
        relationship_name: &str,
    ) -> Option<&'static ChildRelationship> {
        self.child_relationships
            .iter()
            .find(|relationship| relationship.relationship_name == relationship_name)
    }
}

/// The Salesforce API whose describe states an object, and where its records live.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::SObjectApi;
///
/// assert_eq!(serde_json::to_value(SObjectApi::Tooling)?, "Tooling");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum SObjectApi {
    /// The REST API, `/services/data/v<version>/sobjects/<name>`.
    Rest,
    /// The Tooling API, `/services/data/v<version>/tooling/sobjects/<name>`, such as
    /// `PackageInstallRequest`.
    Tooling,
}
