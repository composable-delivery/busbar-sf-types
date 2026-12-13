//! [`SECRET_FIELDS`]: the fields whose values grant access, though their describe type is
//! plain text.

/// A field whose value grants access, and the documentation that says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretField {
    /// The object's API name, such as `ScratchOrgInfo`.
    pub object: &'static str,
    /// The field's API name, such as `AuthCode`.
    pub field: &'static str,
    /// Where Salesforce says the value grants access.
    pub source: SecretSource,
}

/// The Salesforce documentation that makes a [`SecretField`] a secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretSource {
    /// A sentence of a documentation page that says the value grants access.
    Documented {
        /// The page's URL.
        url: &'static str,
        /// The sentence, quoted exactly.
        sentence: &'static str,
    },
    /// Not yet confirmed against the documentation: the field is treated as a secret until a
    /// sentence is found or the entry is removed.
    ToBeConfirmed {
        /// The documentation page to read.
        page: &'static str,
        /// Why the value is believed to grant access.
        belief: &'static str,
    },
}

/// The fields whose values grant access although their describe type is not
/// `encryptedstring`, so no describe fact marks them.
///
/// A field listed here is a `secrecy::SecretString` in the generated record, which is then
/// `Deserialize` only, with a redacted `Debug` and no `JsonSchema`, and the object gets an
/// `<Object>WithoutSecrets` type; `SObjectFieldDescriptor::secret` is `true` for it. A field
/// is listed only with the Salesforce documentation that says its value grants access, or
/// marked [`SecretSource::ToBeConfirmed`].
///
/// An entry that applies to no generated field stops the generation with
/// [`SObjectGenerationError::InapplicableListEntry`](super::SObjectGenerationError::InapplicableListEntry):
/// its object is not in `SOBJECTS` (checked in every run), or its object is read by the run
/// and the field is not in the committed describe or the entry fits it in no way
/// ([`InapplicableReason`](super::InapplicableReason)). An entry for a listed object that the
/// run does not read is checked by the run that reads it. Here that means
/// `FieldNotDescribed`.
///
/// # Examples
///
/// ```
/// use sf_typegen::sobjects::SECRET_FIELDS;
///
/// assert!(SECRET_FIELDS
///     .iter()
///     .any(|secret| (secret.object, secret.field) == ("ScratchOrgInfo", "AuthCode")));
/// ```
pub const SECRET_FIELDS: &[SecretField] = &[
    SecretField {
        object: "ScratchOrgInfo",
        field: "AuthCode",
        source: SecretSource::ToBeConfirmed {
            page: "Object Reference for the Salesforce Platform: ScratchOrgInfo",
            belief: "an OAuth 2.0 authorization code (RFC 6749, section 1.3.1) that is \
                     redeemed once at the scratch org's login URL for its first session",
        },
    },
    SecretField {
        object: "PackageInstallRequest",
        field: "Password",
        source: SecretSource::ToBeConfirmed {
            page: "Tooling API Objects: PackageInstallRequest",
            belief: "the installation key of a key-protected package version, which \
                     authorizes its installation",
        },
    },
];
