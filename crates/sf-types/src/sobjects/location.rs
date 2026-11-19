//! [`Location`].

use serde::{Deserialize, Serialize};

/// The value of a compound geolocation field (describe type `location`).
///
/// Its two members are also fields of their own on the object, such as
/// `Location__Latitude__s` on a custom field; a standard location field's parts are named by
/// their [`compound_field_name`](super::SObjectFieldDescriptor::compound_field_name).
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::Location;
///
/// let location: Location = serde_json::from_str(r#"{"latitude": 48.8566, "longitude": 2.3522}"#)?;
/// assert_eq!(location.longitude, Some(2.3522));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct Location {
    /// The latitude, in degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    /// The longitude, in degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
}
