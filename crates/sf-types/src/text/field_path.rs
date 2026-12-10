//! [`FieldPath`], the name of a field with the object it is a field of.

/// The API name of an object, a `.`, and the API name of a field of it, such as
/// `Account.Industry`.
///
/// The value holds the text a document wrote and refuses none: it does not check that the
/// object or the field exists. [`object`](Self::object) and [`field`](Self::field) are the
/// parts before and after the first `.`, and both are `None` for text without one.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::FieldPath;
///
/// let path = FieldPath::from("Invoice__c.Amount__c");
/// assert_eq!(path.object(), Some("Invoice__c"));
/// assert_eq!(path.field(), Some("Amount__c"));
///
/// let bare = FieldPath::from("Amount__c");
/// assert_eq!(bare.object(), None);
/// assert_eq!(bare.field(), None);
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct FieldPath {
    text: String,
}

text_type!(FieldPath);

impl FieldPath {
    /// Returns the object: the text before the first `.`, or `None` when the text has none.
    #[must_use]
    pub fn object(&self) -> Option<&str> {
        self.text.split_once('.').map(|(object, _)| object)
    }

    /// Returns the field: the text after the first `.`, or `None` when the text has none.
    #[must_use]
    pub fn field(&self) -> Option<&str> {
        self.text.split_once('.').map(|(_, field)| field)
    }
}
