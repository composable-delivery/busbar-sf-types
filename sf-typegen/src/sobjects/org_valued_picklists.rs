//! [`ORG_VALUED_PICKLISTS`]: restricted picklists whose values are the org's own.

/// A restricted picklist whose values one org's describe lists for that org only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrgValuedPicklist {
    /// The object's API name, such as `User`.
    pub object: &'static str,
    /// The field's API name, such as `CurrencyIsoCode`.
    pub field: &'static str,
    /// What the values are, and why another org's differ.
    pub reason: &'static str,
}

/// The restricted picklists whose values are the org's configuration, not the platform's.
///
/// The filter empties their `picklistValues`, so the generated field is a `String` and no
/// org's values reach the crate. The describes of the listed objects were read for this
/// list on 2026-11-18: every other restricted picklist in them lists platform values, such as
/// `TimeZoneSidKey` (426 values) or `ScratchOrgInfo.Status` (5).
///
/// An entry that applies to no generated field stops the generation with
/// [`SObjectGenerationError::InapplicableListEntry`](super::SObjectGenerationError::InapplicableListEntry):
/// its object is not in `SOBJECTS` (checked in every run), or its object is read by the run
/// and the field is not in the committed describe or the entry fits it in no way
/// ([`InapplicableReason`](super::InapplicableReason)). An entry for a listed object that the
/// run does not read is checked by the run that reads it. Here that means
/// `FieldNotDescribed` and `NotRestrictedPicklist`.
///
/// # Examples
///
/// ```
/// use sf_typegen::sobjects::ORG_VALUED_PICKLISTS;
///
/// assert!(ORG_VALUED_PICKLISTS
///     .iter()
///     .any(|picklist| (picklist.object, picklist.field) == ("User", "CurrencyIsoCode")));
/// ```
pub const ORG_VALUED_PICKLISTS: &[OrgValuedPicklist] = &[
    OrgValuedPicklist {
        object: "User",
        field: "CurrencyIsoCode",
        reason: "the ISO 4217 codes of the currencies the org has enabled; a single-currency \
                 org lists only its corporate currency",
    },
    OrgValuedPicklist {
        object: "ApexTrigger",
        field: "TableEnumOrId",
        reason: "the objects of the org a trigger can be defined on, custom objects among them",
    },
    OrgValuedPicklist {
        object: "User",
        field: "DefaultCurrencyIsoCode",
        reason: "the ISO 4217 codes of the currencies the org has enabled; a single-currency \
                 org lists only its corporate currency",
    },
];
