//! [`SettingsListing`], [`settings_types`] and [`settings_type`].

use crate::descriptor::{catalog, TypeDescriptor, TypeKind};
use crate::settings_table::SETTINGS;
use serde::Serialize;

/// What the name of every settings type ends in.
const SUFFIX: &str = "Settings";

/// One settings type the crate generates, listed whether or not its Cargo feature is enabled.
///
/// An org has one component of each settings type. [The registry](crate#terms) has the one
/// type `Settings` for all of them, so the name of a settings type, such as
/// `SecuritySettings`, is not a registry type; [`settings_types`] lists them.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::settings_type;
///
/// let security = settings_type("SecuritySettings").expect("the crate generates it");
/// assert_eq!(security.member(), "Security");
/// assert_eq!(security.module(), "settings::org_settings");
/// assert_eq!(security.feature(), "settings");
/// // The descriptor is there when the feature is enabled.
/// assert_eq!(security.descriptor().is_some(), cfg!(feature = "settings"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SettingsListing {
    name: &'static str,
    member: &'static str,
    module: &'static str,
    feature: &'static str,
}

impl SettingsListing {
    /// The settings type `name`, defined in `module`, which `feature` compiles.
    ///
    /// # Panics
    ///
    /// Panics when `name` is not a component name followed by `Settings`. For a listing built
    /// in a `static`, that is a compile error.
    pub(crate) const fn new(
        name: &'static str,
        module: &'static str,
        feature: &'static str,
    ) -> Self {
        let bytes = name.as_bytes();
        let suffix = SUFFIX.as_bytes();
        assert!(
            bytes.len() > suffix.len(),
            "the name of a settings type is a component name followed by `Settings`"
        );
        let (member, mut end) = bytes.split_at(bytes.len() - suffix.len());
        let mut expected = suffix;
        while let ([found, rest_found @ ..], [wanted, rest_wanted @ ..]) = (end, expected) {
            assert!(
                *found == *wanted,
                "the name of a settings type ends in `Settings`"
            );
            end = rest_found;
            expected = rest_wanted;
        }
        // The name is cut where an ASCII suffix starts, so both parts are UTF-8.
        let Ok(member) = core::str::from_utf8(member) else {
            panic!("the name of a settings type is UTF-8 before `Settings`");
        };
        Self {
            name,
            member,
            module,
            feature,
        }
    }

    /// Returns the Salesforce name of the type, such as `SecuritySettings`: the root element
    /// of its document, and the name of the Rust type.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the name of the type's one component, such as `Security`: the
    /// [`name`](Self::name) without `Settings`. It is the member a `package.xml` lists under
    /// the type `Settings`, the name of the file `settings/Security.settings`, and the
    /// [`TypeDescriptor::settings_member`] of the type's descriptor.
    #[must_use]
    pub const fn member(&self) -> &'static str {
        self.member
    }

    /// Returns the path of the module that defines the type, such as `settings::org_settings`.
    ///
    /// The path is not stable across releases; see
    /// [`ModuleDescriptor`](crate::descriptor::ModuleDescriptor).
    #[must_use]
    pub const fn module(&self) -> &'static str {
        self.module
    }

    /// Returns the Cargo feature that compiles the type in, such as `settings`: the feature
    /// of its [`module`](Self::module).
    #[must_use]
    pub const fn feature(&self) -> &'static str {
        self.feature
    }

    /// Returns the type's descriptor, or `None` when its [`feature`](Self::feature) is not
    /// enabled in this build.
    #[must_use]
    pub fn descriptor(&self) -> Option<&'static TypeDescriptor> {
        catalog()
            .types_named(self.name)
            .find(|t| t.kind() == TypeKind::Settings && t.module() == self.module)
    }
}

/// Returns every settings type the crate generates, in ascending order of name, whether or
/// not its Cargo feature is enabled.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::settings_types;
///
/// // The members to list under `Settings` in a `package.xml`.
/// let members: Vec<&str> = settings_types().iter().map(|listing| listing.member()).collect();
/// assert!(members.contains(&"Security"));
/// ```
#[must_use]
pub fn settings_types() -> &'static [SettingsListing] {
    SETTINGS
}

/// Returns the listing of the settings type whose Salesforce name is `name`, such as
/// `SecuritySettings`, or `None` when the crate generates no settings type of that name.
///
/// The name is that of the type, not of its component: `Security` finds nothing.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::settings_type;
///
/// assert!(settings_type("SecuritySettings").is_some());
/// assert!(settings_type("Security").is_none());
/// assert!(settings_type("ApexClass").is_none());
/// ```
#[must_use]
pub fn settings_type(name: &str) -> Option<&'static SettingsListing> {
    let found = SETTINGS
        .binary_search_by(|listing| listing.name.cmp(name))
        .ok()?;
    SETTINGS.get(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_listings_are_in_strictly_ascending_order_of_name() {
        let names: Vec<&str> = SETTINGS.iter().map(SettingsListing::name).collect();
        assert!(!names.is_empty());
        assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
        for listing in SETTINGS {
            assert_eq!(settings_type(listing.name()), Some(listing));
        }
    }

    #[test]
    fn every_listing_names_a_generated_module_its_feature_and_its_component() {
        for listing in SETTINGS {
            assert_eq!(
                catalog()
                    .module(listing.module())
                    .map(|module| module.feature()),
                Some(listing.feature()),
                "{}: {}",
                listing.name(),
                listing.module()
            );
            assert_eq!(
                format!("{}{SUFFIX}", listing.member()),
                listing.name(),
                "{}",
                listing.name()
            );
            assert!(!listing.member().is_empty());
        }
    }

    #[test]
    fn a_listing_has_its_descriptor_exactly_when_its_feature_is_enabled() {
        for listing in SETTINGS {
            let enabled = catalog()
                .feature(listing.feature())
                .is_some_and(|feature| feature.is_enabled());
            let descriptor = listing.descriptor();
            assert_eq!(descriptor.is_some(), enabled, "{}", listing.name());
            if let Some(descriptor) = descriptor {
                assert_eq!(descriptor.rust_name(), listing.name());
                assert_eq!(descriptor.salesforce_name(), Some(listing.name()));
                assert_eq!(descriptor.settings_member(), Some(listing.member()));
                assert_eq!(descriptor.feature(), listing.feature());
            }
        }
    }

    /// A table of no settings type.
    mod empty {
        crate::descriptor::settings_statics! {
            types {}
        }
    }

    /// A table of one type of the default module and one of another.
    mod two {
        crate::descriptor::settings_statics! {
            default_module "example::settings"
            default_feature "example"
            types {
                "OtherSettings" "example::other" "other",
                "WidgetSettings",
            }
        }
    }

    #[test]
    fn a_row_states_its_module_and_feature_or_has_the_defaults() {
        assert_eq!(empty::SETTINGS, []);
        assert_eq!(
            two::SETTINGS,
            [
                SettingsListing::new("OtherSettings", "example::other", "other"),
                SettingsListing::new("WidgetSettings", "example::settings", "example"),
            ]
        );
        let [other, widget] = two::SETTINGS else {
            panic!("the table has two listings");
        };
        assert_eq!(other.feature(), "other");
        assert_eq!(widget.member(), "Widget");
        assert_eq!(widget.feature(), "example");
        // No generated type has these names, whatever features are enabled.
        assert_eq!(widget.descriptor(), None);
    }

    #[test]
    fn every_compiled_in_settings_type_is_listed() {
        for descriptor in catalog().types() {
            if descriptor.kind() != TypeKind::Settings {
                continue;
            }
            let name = descriptor
                .salesforce_name()
                .expect("a settings type is named");
            let listing = settings_type(name).unwrap_or_else(|| panic!("{name} is listed"));
            assert_eq!(listing.descriptor(), Some(*descriptor), "{name}");
        }
    }
}
