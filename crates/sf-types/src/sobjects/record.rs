//! [`Record`], [`RecordField`] and [`NewRecord`].

use std::hash::Hash;

use serde::de::DeserializeOwned;
use serde::Serialize;

use super::{SObjectDescriptor, SObjectFieldDescriptor};

/// A typed record of one Salesforce object, such as
/// `PermissionSetAssignment`, as the server returns it.
///
/// Every field of a record type is an `Option`, so a record read with only some of its fields
/// still deserializes. A record type is always `DeserializeOwned`; it is also `Serialize`
/// unless it holds a secret (see [the rule for secret fields](super#a-field-that-holds-a-secret)).
///
/// Two types can be records of the same object: the full record and its
/// `<Object>WithoutSecrets`. They share the [`DESCRIPTOR`](Self::DESCRIPTOR) and the
/// [`Field`](Self::Field) enum, and differ in [`FIELDS`](Self::FIELDS).
///
/// The crate that sends requests implements its own request traits for every `Record`, from
/// these facts.
///
/// # Equality
///
/// A record and a `New<Object>` derive `PartialEq, Eq, Hash` unless a field forbids it; then
/// they derive what every field allows:
///
/// | A field of type | Forbids | The type derives |
/// |---|---|---|
/// | `f64` (`double`, `currency`, `percent`), [`Address`](super::Address), [`Location`](super::Location) | `Eq`, `Hash` | `PartialEq` |
/// | `serde_json::Value` (`json`, `anyType`, `complexvalue`) | `Hash` | `PartialEq, Eq` |
/// | `secrecy::SecretString` | every comparison | none (its `…WithoutSecrets` derives by this table) |
///
/// So `PermissionSetAssignment` and `NewScratchOrgInfo` are `Eq + Hash`; `NewApexClass` is
/// `PartialEq` only, because `ApiVersion` is a `double`.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "sobject-permission-set-assignment")] {
/// use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
/// use busbar_sf_types::sobjects::{Record, RecordField};
///
/// fn field_list<R: Record>() -> Vec<&'static str> {
///     R::FIELDS.iter().map(|field| field.api_name()).collect()
/// }
///
/// assert_eq!(field_list::<PermissionSetAssignment>()[0], "Id");
/// # }
/// ```
pub trait Record: DeserializeOwned {
    /// The facts of the object this record belongs to.
    const DESCRIPTOR: &'static SObjectDescriptor;

    /// The enum of every field of the object.
    type Field: RecordField;

    /// The fields this type holds, in the order the describe lists them.
    ///
    /// For the full record it is every field, [`RecordField::ALL`]. For an
    /// `<Object>WithoutSecrets` it is every field whose
    /// [`secret`](SObjectFieldDescriptor::secret) is `false`.
    const FIELDS: &'static [Self::Field];
}

/// A field of one Salesforce object, as a variant of a closed enum.
///
/// The variant serializes as the field's API name, such as `AssigneeId`, and its
/// [`descriptor`](Self::descriptor) states the field's facts.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "sobject-permission-set-assignment")] {
/// use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignmentField;
/// use busbar_sf_types::sobjects::{FieldType, RecordField};
///
/// let field = PermissionSetAssignmentField::AssigneeId;
/// assert_eq!(field.descriptor().field_type, FieldType::Reference);
/// assert_eq!(field.descriptor().reference_to, ["User"]);
/// assert!(!field.descriptor().nillable);
///
/// // A field names its object, so a rule per object needs only the field.
/// fn object_of<F: RecordField>(_field: F) -> &'static str {
///     F::object().api_name
/// }
/// assert_eq!(object_of(field), "PermissionSetAssignment");
/// # }
/// ```
pub trait RecordField: Copy + Eq + Hash + Serialize + DeserializeOwned + 'static {
    /// The full record of the object the field belongs to, such as `PermissionSetAssignment`
    /// for `PermissionSetAssignmentField`.
    ///
    /// It is the full record, never `<Object>WithoutSecrets`, which shares the field enum.
    type Record: Record<Field = Self>;

    /// Every field of the object, in the order the describe lists them.
    const ALL: &'static [Self];

    /// Returns the field's facts.
    fn descriptor(self) -> &'static SObjectFieldDescriptor;

    /// Returns the field's API name, such as `AssigneeId`.
    fn api_name(self) -> &'static str {
        self.descriptor().api_name
    }

    /// Returns the facts of the field's object, the [`Record::DESCRIPTOR`] of
    /// [`Record`](Self::Record).
    #[must_use]
    fn object() -> &'static SObjectDescriptor {
        <Self::Record as Record>::DESCRIPTOR
    }
}

/// The fields a create of one Salesforce object sends, such as
/// `NewPermissionSetAssignment`.
///
/// It exists only for an object whose snapshot describes it as
/// [`createable`](super::SObjectDescriptor::createable): `Organization` and
/// `SubscriberPackageVersion` have no `New…` type. It holds the fields whose describe says
/// [`createable`](SObjectFieldDescriptor::createable), as described in the snapshot, so a
/// field the snapshot's user could not create is absent here and present on the record; the
/// server still decides what a create may set. A field that is not [`nillable`](SObjectFieldDescriptor::nillable) and not
/// [`defaulted_on_create`](SObjectFieldDescriptor::defaulted_on_create) must be given, so
/// it is not an `Option`; every other field is.
///
/// A createable field that holds a secret, such as `PackageInstallRequest.Password`, is
/// **left out**: no `New<Object>` type holds a secret. Its descriptor says
/// [`supplied_at_send`](SObjectFieldDescriptor::supplied_at_send), the type lists it in
/// [`SUPPLIED_AT_SEND`](Self::SUPPLIED_AT_SEND), and the crate that sends the create adds
/// its value to the request body then. So every `New<Object>` type is a full serde value:
/// `Serialize`, `Deserialize`, `Debug` and, with the `schemars` feature, `JsonSchema`.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "sobject-permission-set-assignment")] {
/// use busbar_sf_types::record_id::RecordId;
/// use busbar_sf_types::sobjects::permission_set_assignment::NewPermissionSetAssignment;
///
/// let assignee: RecordId = "005000000000001".parse()?;
/// let new = NewPermissionSetAssignment::new(assignee);
/// assert_eq!(
///     serde_json::to_value(&new)?,
///     serde_json::json!({"AssigneeId": "005000000000001AAA"})
/// );
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait NewRecord: Serialize + DeserializeOwned {
    /// The record type of the object a create of this type makes.
    type Record: Record;

    /// The fields this type leaves out because they are secret, which the sender supplies
    /// when it sends the create, in the record's field order; empty for most objects, and
    /// for `NewPermissionSetAssignment`.
    ///
    /// Each is a field whose descriptor says
    /// [`supplied_at_send`](SObjectFieldDescriptor::supplied_at_send).
    const SUPPLIED_AT_SEND: &'static [<Self::Record as Record>::Field];
}
