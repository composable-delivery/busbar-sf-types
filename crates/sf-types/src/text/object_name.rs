//! [`ObjectName`], the API name of an object.

/// The API name of an object, such as `Account` or `Invoice__c`.
///
/// The value holds the text a document wrote and refuses none: it does not check that the text
/// is a well-formed name or that the object exists.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::ObjectName;
///
/// let name = ObjectName::from("Invoice__c");
/// assert_eq!(name.as_str(), "Invoice__c");
/// assert_eq!(name, "Invoice__c");
/// assert_eq!(serde_json::to_string(&name)?, r#""Invoice__c""#);
/// # Ok::<(), serde_json::Error>(())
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
pub struct ObjectName {
    text: String,
}

text_type!(ObjectName);
