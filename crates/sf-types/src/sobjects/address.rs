//! [`Address`].

use serde::{Deserialize, Serialize};

/// The value of a compound address field, such as `User.Address` (describe type `address`).
///
/// Each member is also a field of its own on the object, such as `City`, whose
/// [`compound_field_name`](super::SObjectFieldDescriptor::compound_field_name) is the
/// address field; a create or update writes those fields, not this value.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::Address;
///
/// let address: Address = serde_json::from_str(
///     r#"{"city": "Paris", "countryCode": "FR", "latitude": 48.8566}"#,
/// )?;
/// assert_eq!(address.city.as_deref(), Some("Paris"));
/// assert_eq!(address.country_code.as_deref(), Some("FR"));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Address {
    /// The street, which can span lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// The city.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// The state or province, as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The state or province's code, when the org has state and country picklists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_code: Option<String>,
    /// The postal code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// The country, as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// The country's code, when the org has state and country picklists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// The latitude, in degrees, of the geocoded address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    /// The longitude, in degrees, of the geocoded address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    /// How precise the geocoding is, such as `Address` or `Zip`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geocode_accuracy: Option<String>,
}
