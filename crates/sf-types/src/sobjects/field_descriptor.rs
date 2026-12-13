//! [`SObjectFieldDescriptor`].

use serde::Serialize;

use super::FieldType;

/// The facts of one field of a Salesforce object, from its describe.
///
/// Every member except [`rust_name`](Self::rust_name) and [`secret`](Self::secret) is the
/// describe member of the same name in snake case. A number the describe gives as `0` for a
/// type it does not apply to, such as the `length` of a `boolean`, is `0` here too.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "sobject-permission-set-assignment")] {
/// use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignmentField;
/// use busbar_sf_types::sobjects::{FieldType, RecordField};
///
/// let expiration = PermissionSetAssignmentField::ExpirationDate.descriptor();
/// assert_eq!(expiration.field_type, FieldType::DateTime);
/// assert!(expiration.nillable && expiration.createable && expiration.updateable);
/// assert!(!expiration.secret);
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct SObjectFieldDescriptor {
    /// The field's API name, such as `AssigneeId` (describe `name`).
    pub api_name: &'static str,
    /// The name of the record type's Rust field, such as `assignee_id`.
    pub rust_name: &'static str,
    /// The describe type, such as `reference` (describe `type`).
    pub field_type: FieldType,
    /// The SOAP type of the value, such as `tns:ID` or `xsd:dateTime` (describe `soapType`).
    pub soap_type: &'static str,
    /// A refinement of the type, such as `plaintextarea`, `richtextarea`, `personname` or
    /// `imageurl` (describe `extraTypeInfo`).
    pub extra_type_info: Option<&'static str>,
    /// Whether the field can hold no value (describe `nillable`).
    pub nillable: bool,
    /// Whether a create could set the field, as described in the snapshot (describe
    /// `createable`); see [`SObjectDescriptor`](super::SObjectDescriptor#as-described-in-the-snapshot).
    ///
    /// A field the snapshot's user could not set reads `false`: it is absent from
    /// `New<Object>` and present, as an `Option`, on the record.
    pub createable: bool,
    /// Whether an update could change the field, as described in the snapshot (describe
    /// `updateable`).
    pub updateable: bool,
    /// Whether Salesforce gives the field a value on create when none is sent (describe
    /// `defaultedOnCreate`).
    pub defaulted_on_create: bool,
    /// Whether a SOQL `WHERE` clause can name the field (describe `filterable`).
    pub filterable: bool,
    /// Whether a SOQL `ORDER BY` clause can name the field (describe `sortable`).
    pub sortable: bool,
    /// Whether a SOQL `GROUP BY` clause can name the field (describe `groupable`).
    pub groupable: bool,
    /// Whether two records cannot hold the same value (describe `unique`).
    pub unique: bool,
    /// Whether the field is an external ID that an upsert can match on (describe
    /// `externalId`).
    pub external_id: bool,
    /// Whether a record can be looked up by the field's value (describe `idLookup`).
    pub id_lookup: bool,
    /// Whether Salesforce computes the value from a formula (describe `calculated`).
    pub calculated: bool,
    /// Whether Salesforce stores the value encrypted (describe `encrypted`).
    pub encrypted: bool,
    /// The largest number of characters a text value holds (describe `length`).
    pub length: u32,
    /// The largest number of bytes a text value holds (describe `byteLength`).
    pub byte_length: u32,
    /// The largest number of digits a number holds (describe `precision`).
    pub precision: u32,
    /// The number of digits after the decimal point (describe `scale`).
    pub scale: u32,
    /// The largest number of digits an integer holds (describe `digits`).
    pub digits: u32,
    /// The objects a reference can point to, such as `["User"]` (describe `referenceTo`).
    ///
    /// A reference with two or more targets is polymorphic; the target of one value is the
    /// object whose [`key_prefix`](super::SObjectDescriptor::key_prefix) is the ID's.
    ///
    /// A describe may name targets on a field whose [`field_type`](Self::field_type) is not
    /// [`Reference`](super::FieldType::Reference), such as `ApexTrigger.EntityDefinitionId`
    /// (a `string` naming `EntityDefinition`). The fact is recorded as described, and the
    /// field keeps its describe type: text, not a `RecordId`.
    pub reference_to: &'static [&'static str],
    /// The name a SOQL query uses to follow the reference, such as `Assignee` (describe
    /// `relationshipName`).
    pub relationship_name: Option<&'static str>,
    /// Whether the reference's target object can differ between records (describe
    /// `polymorphicForeignKey`).
    pub polymorphic_foreign_key: bool,
    /// Whether deleting the referenced record deletes this one (describe `cascadeDelete`).
    pub cascade_delete: bool,
    /// Whether the referenced record cannot be deleted while this one points to it (describe
    /// `restrictedDelete`).
    pub restricted_delete: bool,
    /// The compound field this field is a part of, such as `Address` for `City` (describe
    /// `compoundFieldName`).
    pub compound_field_name: Option<&'static str>,
    /// Whether a picklist accepts only its listed values (describe `restrictedPicklist`).
    pub restricted_picklist: bool,
    /// The values of a restricted picklist, in describe order (describe
    /// `picklistValues[].value`).
    ///
    /// It is empty for an unrestricted picklist, whose values an org's administrators
    /// change, and for a picklist whose values are the org's own, such as
    /// `User.CurrencyIsoCode`.
    pub picklist_values: &'static [&'static str],
    /// Whether the value grants access, so the record type holds it as a
    /// `secrecy::SecretString` (see [the rule](super#a-field-that-holds-a-secret)).
    ///
    /// It is `true` for every [`FieldType::EncryptedString`] field and for every field
    /// `sf-typegen` names in its secret-field list, each with the Salesforce documentation
    /// that says so.
    pub secret: bool,
    /// Whether the field is [`secret`](Self::secret) and
    /// [`createable`](Self::createable), so its `New<Object>` type leaves it out and the
    /// crate that sends the create supplies its value then, such as
    /// `PackageInstallRequest.Password`.
    ///
    /// It is `secret && createable`, always; the `New<Object>` type lists these fields in
    /// [`NewRecord::SUPPLIED_AT_SEND`](super::NewRecord::SUPPLIED_AT_SEND).
    pub supplied_at_send: bool,
}

/// Builds a field descriptor in a `const` or `static`, the one way generated code makes one,
/// as [`SObjectDescriptor::new`](super::SObjectDescriptor::new) does for an object.
///
/// [`new`](Self::new) takes the facts every field has; every other fact starts empty
/// (`false`, `0`, `None`, `&[]`) and has one `with_<fact>`. [`with_secret`](Self::with_secret)
/// also sets [`supplied_at_send`](Self::supplied_at_send) to `secret && createable`, and so
/// does [`with_createable`](Self::with_createable), whichever comes last.
impl SObjectFieldDescriptor {
    /// Returns the descriptor of the field `api_name`, held in the record's Rust field
    /// `rust_name`, of describe type `field_type` and SOAP type `soap_type`.
    #[must_use]
    pub const fn new(
        api_name: &'static str,
        rust_name: &'static str,
        field_type: FieldType,
        soap_type: &'static str,
    ) -> Self {
        Self {
            api_name,
            rust_name,
            field_type,
            soap_type,
            extra_type_info: None,
            nillable: false,
            createable: false,
            updateable: false,
            defaulted_on_create: false,
            filterable: false,
            sortable: false,
            groupable: false,
            unique: false,
            external_id: false,
            id_lookup: false,
            calculated: false,
            encrypted: false,
            length: 0,
            byte_length: 0,
            precision: 0,
            scale: 0,
            digits: 0,
            reference_to: &[],
            relationship_name: None,
            polymorphic_foreign_key: false,
            cascade_delete: false,
            restricted_delete: false,
            compound_field_name: None,
            restricted_picklist: false,
            picklist_values: &[],
            secret: false,
            supplied_at_send: false,
        }
    }

    /// Sets [`extra_type_info`](Self::extra_type_info).
    #[must_use]
    pub const fn with_extra_type_info(mut self, extra_type_info: &'static str) -> Self {
        self.extra_type_info = Some(extra_type_info);
        self
    }

    /// Sets [`nillable`](Self::nillable).
    #[must_use]
    pub const fn with_nillable(mut self, nillable: bool) -> Self {
        self.nillable = nillable;
        self
    }

    /// Sets [`createable`](Self::createable), and [`supplied_at_send`](Self::supplied_at_send)
    /// to `secret && createable`.
    #[must_use]
    pub const fn with_createable(mut self, createable: bool) -> Self {
        self.createable = createable;
        self.supplied_at_send = self.secret && createable;
        self
    }

    /// Sets [`updateable`](Self::updateable).
    #[must_use]
    pub const fn with_updateable(mut self, updateable: bool) -> Self {
        self.updateable = updateable;
        self
    }

    /// Sets [`defaulted_on_create`](Self::defaulted_on_create).
    #[must_use]
    pub const fn with_defaulted_on_create(mut self, defaulted_on_create: bool) -> Self {
        self.defaulted_on_create = defaulted_on_create;
        self
    }

    /// Sets [`filterable`](Self::filterable).
    #[must_use]
    pub const fn with_filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Sets [`sortable`](Self::sortable).
    #[must_use]
    pub const fn with_sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Sets [`groupable`](Self::groupable).
    #[must_use]
    pub const fn with_groupable(mut self, groupable: bool) -> Self {
        self.groupable = groupable;
        self
    }

    /// Sets [`unique`](Self::unique).
    #[must_use]
    pub const fn with_unique(mut self, unique: bool) -> Self {
        self.unique = unique;
        self
    }

    /// Sets [`external_id`](Self::external_id).
    #[must_use]
    pub const fn with_external_id(mut self, external_id: bool) -> Self {
        self.external_id = external_id;
        self
    }

    /// Sets [`id_lookup`](Self::id_lookup).
    #[must_use]
    pub const fn with_id_lookup(mut self, id_lookup: bool) -> Self {
        self.id_lookup = id_lookup;
        self
    }

    /// Sets [`calculated`](Self::calculated).
    #[must_use]
    pub const fn with_calculated(mut self, calculated: bool) -> Self {
        self.calculated = calculated;
        self
    }

    /// Sets [`encrypted`](Self::encrypted).
    #[must_use]
    pub const fn with_encrypted(mut self, encrypted: bool) -> Self {
        self.encrypted = encrypted;
        self
    }

    /// Sets [`length`](Self::length).
    #[must_use]
    pub const fn with_length(mut self, length: u32) -> Self {
        self.length = length;
        self
    }

    /// Sets [`byte_length`](Self::byte_length).
    #[must_use]
    pub const fn with_byte_length(mut self, byte_length: u32) -> Self {
        self.byte_length = byte_length;
        self
    }

    /// Sets [`precision`](Self::precision).
    #[must_use]
    pub const fn with_precision(mut self, precision: u32) -> Self {
        self.precision = precision;
        self
    }

    /// Sets [`scale`](Self::scale).
    #[must_use]
    pub const fn with_scale(mut self, scale: u32) -> Self {
        self.scale = scale;
        self
    }

    /// Sets [`digits`](Self::digits).
    #[must_use]
    pub const fn with_digits(mut self, digits: u32) -> Self {
        self.digits = digits;
        self
    }

    /// Sets [`reference_to`](Self::reference_to).
    #[must_use]
    pub const fn with_reference_to(mut self, reference_to: &'static [&'static str]) -> Self {
        self.reference_to = reference_to;
        self
    }

    /// Sets [`relationship_name`](Self::relationship_name).
    #[must_use]
    pub const fn with_relationship_name(mut self, relationship_name: &'static str) -> Self {
        self.relationship_name = Some(relationship_name);
        self
    }

    /// Sets [`polymorphic_foreign_key`](Self::polymorphic_foreign_key).
    #[must_use]
    pub const fn with_polymorphic_foreign_key(mut self, polymorphic_foreign_key: bool) -> Self {
        self.polymorphic_foreign_key = polymorphic_foreign_key;
        self
    }

    /// Sets [`cascade_delete`](Self::cascade_delete).
    #[must_use]
    pub const fn with_cascade_delete(mut self, cascade_delete: bool) -> Self {
        self.cascade_delete = cascade_delete;
        self
    }

    /// Sets [`restricted_delete`](Self::restricted_delete).
    #[must_use]
    pub const fn with_restricted_delete(mut self, restricted_delete: bool) -> Self {
        self.restricted_delete = restricted_delete;
        self
    }

    /// Sets [`compound_field_name`](Self::compound_field_name).
    #[must_use]
    pub const fn with_compound_field_name(mut self, compound_field_name: &'static str) -> Self {
        self.compound_field_name = Some(compound_field_name);
        self
    }

    /// Sets [`restricted_picklist`](Self::restricted_picklist).
    #[must_use]
    pub const fn with_restricted_picklist(mut self, restricted_picklist: bool) -> Self {
        self.restricted_picklist = restricted_picklist;
        self
    }

    /// Sets [`picklist_values`](Self::picklist_values).
    #[must_use]
    pub const fn with_picklist_values(mut self, picklist_values: &'static [&'static str]) -> Self {
        self.picklist_values = picklist_values;
        self
    }

    /// Sets [`secret`](Self::secret), and [`supplied_at_send`](Self::supplied_at_send) to
    /// `secret && createable`.
    #[must_use]
    pub const fn with_secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self.supplied_at_send = secret && self.createable;
        self
    }
}
