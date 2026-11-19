//! [`VALUE_TYPE_FIELDS`]: the fields whose platform rule is stricter than their describe
//! type, so a generated record holds a checked value type.

/// A checked value type of `busbar_sf_types::values`, and what using it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ValueType {
    /// `busbar_sf_types::values::Username`.
    Username,
    /// `busbar_sf_types::values::OrgName`.
    OrgName,
    /// `busbar_sf_types::values::DurationDays`.
    DurationDays,
    /// `busbar_sf_types::values::Features`.
    Features,
    /// `busbar_sf_types::values::Origin`.
    Origin,
}

impl ValueType {
    /// Returns the type's path, such as `::busbar_sf_types::values::Username`, as generated
    /// code names it in either target crate.
    #[must_use]
    pub const fn rust_path(self) -> &'static str {
        match self {
            Self::Username => "::busbar_sf_types::values::Username",
            Self::OrgName => "::busbar_sf_types::values::OrgName",
            Self::DurationDays => "::busbar_sf_types::values::DurationDays",
            Self::Features => "::busbar_sf_types::values::Features",
            Self::Origin => "::busbar_sf_types::values::Origin",
        }
    }

    /// Returns the `busbar-sf-types` feature the type needs, which the object's
    /// `sobject-<kebab>` feature turns on, or `None` for a type that is always compiled.
    #[must_use]
    pub const fn feature(self) -> Option<&'static str> {
        match self {
            Self::Username | Self::OrgName => Some("text-pattern"),
            Self::Origin => Some("origin"),
            Self::DurationDays | Self::Features => None,
        }
    }
}

/// Where a [`ValueTypeField`]'s type replaces the describe's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValueTypeScope {
    /// In the record and in `New<Object>`. Only for a rule that is the platform's own, so a
    /// value the server returns always passes it and a read never fails on it.
    RecordAndNew,
    /// In `New<Object>` only; the record keeps the describe's type. For a rule that may be
    /// stricter than the platform's (to be confirmed), so a read never fails on a value the
    /// platform allowed.
    NewOnly,
    /// In the record only, for a field the server sets.
    RecordOnly,
}

/// The Salesforce documentation of a [`ValueTypeField`]'s rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSource {
    /// A sentence of a documentation page that states the rule.
    Documented {
        /// The page's URL.
        url: &'static str,
        /// The sentence, quoted exactly.
        sentence: &'static str,
    },
    /// Not yet confirmed against the documentation.
    ToBeConfirmed {
        /// The documentation page to read.
        page: &'static str,
        /// The rule as it is believed to be, and where the belief comes from.
        belief: &'static str,
    },
}

/// A field whose generated type is a checked value type instead of its describe type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueTypeField {
    /// The object's API name, such as `ScratchOrgInfo`.
    pub object: &'static str,
    /// The field's API name, such as `OrgName`.
    pub field: &'static str,
    /// The checked type.
    pub value_type: ValueType,
    /// Where it replaces the describe's type.
    pub scope: ValueTypeScope,
    /// The documented rule.
    pub source: RuleSource,
}

/// The fields whose platform rule is stricter than their describe type, beside
/// [`SECRET_FIELDS`](super::SECRET_FIELDS).
///
/// The generator writes the [`ValueType`] in place of the describe's Rust type where the
/// entry's [`ValueTypeScope`] says, inside the `Option` as for every field, and turns on the
/// type's [`feature`](ValueType::feature) from the object's feature. A describe `url` field
/// in general stays text, since it holds whatever a user typed; only `LoginUrl`, which the
/// server writes, is an `Origin`.
///
/// An entry that applies to no generated field stops the generation with
/// [`SObjectGenerationError::InapplicableListEntry`](super::SObjectGenerationError::InapplicableListEntry):
/// its object is not in `SOBJECTS` (checked in every run), or its object is read by the run
/// and the field is not in the committed describe or the entry fits it in no way
/// ([`InapplicableReason`](super::InapplicableReason)). An entry for a listed object that the
/// run does not read is checked by the run that reads it. Here that means
/// `FieldNotDescribed`, `NotCreateable` (a `NewOnly` entry on a field `New<Object>` does not
/// hold) and `DescribeTypeNotAccepted`.
///
/// # Examples
///
/// ```
/// use sf_typegen::sobjects::{ValueType, VALUE_TYPE_FIELDS};
///
/// assert!(VALUE_TYPE_FIELDS.iter().any(|entry| {
///     (entry.object, entry.field, entry.value_type)
///         == ("ScratchOrgInfo", "DurationDays", ValueType::DurationDays)
/// }));
/// ```
pub const VALUE_TYPE_FIELDS: &[ValueTypeField] = &[
    ValueTypeField {
        object: "ScratchOrgInfo",
        field: "DurationDays",
        value_type: ValueType::DurationDays,
        scope: ValueTypeScope::RecordAndNew,
        source: RuleSource::ToBeConfirmed {
            page: "Salesforce DX Developer Guide: Scratch Org Definition File",
            belief: "a scratch org lives 1 to 30 days; the earlier busbar-sf-rest rule",
        },
    },
    ValueTypeField {
        object: "ScratchOrgInfo",
        field: "Features",
        value_type: ValueType::Features,
        scope: ValueTypeScope::RecordAndNew,
        source: RuleSource::ToBeConfirmed {
            page: "Salesforce DX Developer Guide: Scratch Org Features",
            belief: "the features are one text value separated by `;`; every text reads",
        },
    },
    ValueTypeField {
        object: "ScratchOrgInfo",
        field: "OrgName",
        value_type: ValueType::OrgName,
        scope: ValueTypeScope::NewOnly,
        source: RuleSource::ToBeConfirmed {
            page: "Object Reference for the Salesforce Platform: ScratchOrgInfo",
            belief: "1 to 80 ASCII characters; stricter than the platform may be",
        },
    },
    ValueTypeField {
        object: "ScratchOrgInfo",
        field: "Username",
        value_type: ValueType::Username,
        scope: ValueTypeScope::NewOnly,
        source: RuleSource::ToBeConfirmed {
            page: "Salesforce Help: user name requirements",
            belief: "an email address form of at most 80 characters; the type refuses some \
                     forms the platform may accept",
        },
    },
    ValueTypeField {
        object: "ScratchOrgInfo",
        field: "LoginUrl",
        value_type: ValueType::Origin,
        scope: ValueTypeScope::RecordOnly,
        source: RuleSource::ToBeConfirmed {
            page: "Object Reference for the Salesforce Platform: ScratchOrgInfo",
            belief: "the server writes the scratch org's HTTPS login origin",
        },
    },
    ValueTypeField {
        object: "User",
        field: "Username",
        value_type: ValueType::Username,
        scope: ValueTypeScope::NewOnly,
        source: RuleSource::ToBeConfirmed {
            page: "Salesforce Help: user name requirements",
            belief: "as ScratchOrgInfo.Username",
        },
    },
];
