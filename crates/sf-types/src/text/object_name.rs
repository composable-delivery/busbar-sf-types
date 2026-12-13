//! [`ObjectName`], the API name of an object.

use std::str::FromStr;

use super::api_name::{self, ApiNameError};

/// The API name of an object, such as `Account` or `ns__Invoice__c`.
///
/// This type accepts the texts [`API_NAME_PATTERN`](super::API_NAME_PATTERN) matches: an
/// ASCII letter, then ASCII letters, digits and `_`. It refuses every other text, so a
/// document whose element holds one is not read. An optional field reads an empty element as
/// absent. The type does not check that an org has the object.
///
/// The text is held as given. Salesforce compares API names without regard to case; this
/// type's `Eq`, `Ord` and `Hash` compare the text exactly.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::ObjectName;
///
/// let name: ObjectName = "Invoice__c".parse()?;
/// assert_eq!(name.as_str(), "Invoice__c");
/// assert_eq!(name, "Invoice__c");
/// assert!("".parse::<ObjectName>().is_err());
/// assert!("Account.Name".parse::<ObjectName>().is_err());
///
/// let json = serde_json::to_string(&name).expect("a string");
/// assert_eq!(json, r#""Invoice__c""#);
/// assert!(serde_json::from_str::<ObjectName>(r#""2024 Invoices""#).is_err());
/// # Ok::<(), busbar_sf_types::text::ParseObjectNameError>(())
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(extend("pattern" = super::API_NAME_PATTERN)))]
pub struct ObjectName {
    text: String,
}

super::text_type!(ObjectName);

impl FromStr for ObjectName {
    type Err = ParseObjectNameError;

    /// Parses the form [`ObjectName`] states.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::try_from(text.to_owned())
    }
}

impl TryFrom<String> for ObjectName {
    type Error = ParseObjectNameError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        match api_name::check(&text) {
            Ok(()) => Ok(Self { text }),
            Err(reason) => Err(ParseObjectNameError { text, reason }),
        }
    }
}

/// An error returned when text is not an [`ObjectName`].
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::{ApiNameError, ObjectName};
///
/// let error = "".parse::<ObjectName>().expect_err("the empty text is refused");
/// assert_eq!(error.reason(), ApiNameError::Empty);
/// assert_eq!(error.text(), "");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("{text:?} is not the name of an object: {reason}")]
pub struct ParseObjectNameError {
    text: String,
    reason: ApiNameError,
}

impl ParseObjectNameError {
    /// Returns the text that was refused.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the text that was refused, consuming the error.
    #[must_use]
    pub fn into_text(self) -> String {
        self.text
    }

    /// Returns why the text was refused.
    #[must_use]
    pub fn reason(&self) -> ApiNameError {
        self.reason
    }
}
