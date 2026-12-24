//! [`documentation_guide_title`], [`documentation_page_url`] and
//! [`TypeDescriptor::documentation_url`](crate::descriptor::TypeDescriptor::documentation_url).

use crate::descriptor::{TypeDescriptor, TypeKind};
use crate::documentation_table::{GUIDE, PAGES};

/// Returns the title of the guide whose pages [`documentation_page_url`] finds: `Metadata API
/// Developer Guide`.
#[must_use]
pub fn documentation_guide_title() -> &'static str {
    GUIDE
}

/// Returns the URL of the page of the [guide](documentation_guide_title) that documents the metadata
/// type named `name`, or `None` when the guide's index of pages lists none under that name.
///
/// The name is matched exactly, as the guide writes it. The guide has pages under names that
/// no generated type has, such as `Settings`, the type under which an org lists every one of
/// its settings.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::documentation_page_url;
///
/// assert_eq!(
///     documentation_page_url("Settings"),
///     Some("https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/meta-settings.html")
/// );
/// assert_eq!(documentation_page_url("settings"), None);
/// ```
#[must_use]
pub fn documentation_page_url(name: &str) -> Option<&'static str> {
    let found = PAGES.binary_search_by(|(page, _)| (*page).cmp(name)).ok()?;
    let (_, url) = PAGES.get(found)?;
    Some(url)
}

/// The page that documents a type. Only the `documentation-links` feature has this method.
impl TypeDescriptor {
    /// Returns the URL of the page of the [guide](documentation_guide_title) that documents
    /// this type: the page [`documentation_page_url`] finds under its Salesforce name.
    ///
    /// It is `None` in three cases:
    ///
    /// - the type has no Salesforce name;
    /// - the guide lists no page under the name;
    /// - the type is a [`TypeKind::ToolingRecord`] or a [`TypeKind::Index`], which is no type
    ///   of the Metadata API whatever its name.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::metadata::apex::ApexClass;
    ///
    /// assert_eq!(
    ///     ApexClass::DESCRIPTOR.documentation_url(),
    ///     Some("https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/metadata-apexclass.html")
    /// );
    /// # }
    /// ```
    #[must_use]
    pub fn documentation_url(&self) -> Option<&'static str> {
        match self.kind {
            TypeKind::MetadataComponent
            | TypeKind::Settings
            | TypeKind::MetadataBase
            | TypeKind::NestedValue
            | TypeKind::Enum => documentation_page_url(self.salesforce_name?),
            TypeKind::ToolingRecord | TypeKind::Index => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_are_in_strictly_ascending_order_of_name() {
        let names: Vec<&str> = PAGES.iter().map(|(name, _)| *name).collect();
        assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn every_page_is_found_by_its_name() {
        assert!(!PAGES.is_empty());
        for (name, url) in PAGES {
            assert_eq!(documentation_page_url(name), Some(*url), "{name}");
        }
    }
}
