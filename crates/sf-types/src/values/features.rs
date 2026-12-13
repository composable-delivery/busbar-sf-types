//! [`Features`], the features enabled in a scratch org.

use std::fmt;
use std::str::FromStr;

/// The features enabled in a scratch org, such as `API` and `AuthorApex`.
///
/// `ScratchOrgInfo.Features` writes them as one text value, separated by `;`. A feature may
/// carry a quantity after a `:`, such as `MultiCurrency` or `PersonAccounts:1`.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::Features;
///
/// let features: Features = "API;AuthorApex".parse()?;
/// assert_eq!(features.names(), ["API", "AuthorApex"]);
/// assert_eq!(features.to_string(), "API;AuthorApex");
/// # Ok::<(), std::convert::Infallible>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
#[serde(from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Features {
    names: Vec<String>,
}

impl Features {
    /// Returns the feature names, in the order Salesforce wrote them.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::Features;
    ///
    /// assert!(Features::default().names().is_empty());
    /// ```
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }
}

impl fmt::Display for Features {
    /// Writes the names separated by `;`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.names.join(";"))
    }
}

impl FromStr for Features {
    type Err = std::convert::Infallible;

    /// Splits the text at `;`, leaving out empty names.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            names: text
                .split(';')
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect(),
        })
    }
}

impl From<String> for Features {
    fn from(text: String) -> Self {
        let Ok(features) = text.parse();
        features
    }
}

impl From<Features> for String {
    fn from(features: Features) -> Self {
        features.to_string()
    }
}
