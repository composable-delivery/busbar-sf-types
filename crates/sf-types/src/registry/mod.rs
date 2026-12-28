//! The metadata types of [the registry](crate#terms), Salesforce's source-deploy-retrieve
//! registry: their names, directories, file suffixes, child types and strategies.
//!
//! One [`RegisteredType`] for each type the registry file lists, in [`types`], and one for each
//! child type, in the [`children`](RegisteredType::children) of its parent. The file is
//! `metadataRegistry.json` of the [source-deploy-retrieve] library, which is Apache-2.0
//! licensed; [`SOURCE_COMMIT`] is the commit it was copied at, and `ATTRIBUTION.md` of this
//! repository names the licence and the copyright holder.
//!
//! | Lookup | Function | The registry's index |
//! |---|---|---|
//! | by name | [`type_named`] | `types`, and each parent's `children.types` |
//! | by id | [`type_with_id`] | the keys of `types`, and of each parent's `children.types` |
//! | by file suffix or legacy suffix | [`type_with_suffix`] | `suffixes`, then each parent's `children.suffixes` |
//! | by directory | [`types_in`] | the `directoryName` of each type |
//! | by required directory | [`strict_directory`] | `strictDirectoryNames` |
//! | child to parent | [`parent_of`] | `childTypes` |
//! | by generated type | [`type_of`] | none: the generator writes the name into each [`TypeDescriptor`] |
//!
//! A link between types, [`folder_type`](RegisteredType::folder_type),
//! [`folder_content_type`](RegisteredType::folder_content_type) or
//! [`alias_for`](RegisteredType::alias_for), holds an id; [`RegisteredType::folder`],
//! [`RegisteredType::folder_content`] and [`RegisteredType::alias`] follow it.
//!
//! [`child_components`] finds the child components inside the XML document of a parent
//! component, such as the fields of a custom object.
//!
//! The registry names strategies for finding and converting a type's files: [`Adapter`],
//! [`Transformer`], [`Decomposition`], [`Recomposition`] and [`Transport`]. They are names. This module does
//! not resolve files or convert between formats.
//!
//! [`RegisteredType::descriptor`] links a type to the generated type of the same name. It
//! follows the [catalog](crate::descriptor::catalog), so it finds the types whose Cargo
//! feature is enabled. [`type_of`] is the link in the other direction, and it differs for org
//! settings: the registry has the one type `Settings` for all of them, so `type_of` gives that
//! type for `SecuritySettings`, whose component is the file `settings/Security.settings`, and
//! `Settings` has no descriptor. That holds for `IndustriesManufacturingSettings` too, although
//! the registry lists a type of that name: an org returns its component as
//! `settings/IndustriesManufacturing.settings`.
//!
//! # Examples
//!
//! ```
//! use busbar_sf_types::registry::{self, Adapter};
//!
//! let class = registry::type_named("ApexClass").expect("the registry lists ApexClass");
//! assert_eq!(class.directory_name(), "classes");
//! assert_eq!(class.suffix(), Some("cls"));
//! assert_eq!(class.adapter(), Adapter::MatchingContentFile);
//!
//! let field = registry::type_with_suffix("field").expect("field is the suffix of CustomField");
//! let parent = registry::parent_of(field).expect("CustomField has a parent");
//! assert_eq!(parent.name(), "CustomObject");
//! ```
//!
//! [source-deploy-retrieve]: https://github.com/forcedotcom/source-deploy-retrieve

mod children;
mod registered_type;
mod strategy;
mod table;

use std::sync::OnceLock;

use crate::descriptor::TypeDescriptor;

pub use children::{
    child_components, ChildComponent, CHILDREN_MAX, CHILDREN_MAX_DEPTH, CHILDREN_MAX_NAME_LEN,
};
pub use registered_type::{Enrichment, RegisteredType};
pub use strategy::{Adapter, Decomposition, Recomposition, Transformer, Transport};

/// The commit of the source-deploy-retrieve repository that the registry was copied at.
pub const SOURCE_COMMIT: &str = table::SOURCE_COMMIT;

/// Returns the top-level types, sorted by [`name`](RegisteredType::name).
#[must_use]
pub fn types() -> &'static [RegisteredType] {
    &table::TYPES
}

/// Returns the type named `name`, such as `ApexClass` or the child type `CustomField`.
///
/// The name is matched exactly, in the case the Metadata API uses.
#[must_use]
pub fn type_named(name: &str) -> Option<&'static RegisteredType> {
    let top_level = types();
    if let Ok(index) = top_level.binary_search_by(|entry| entry.name().cmp(name)) {
        return Some(&top_level[index]);
    }
    top_level
        .iter()
        .flat_map(|parent| parent.children().iter())
        .find(|child| child.name() == name)
}

/// Returns the type whose entry describes the document of the generated type `descriptor`,
/// with its directory and its file suffix: the type named by
/// [`TypeDescriptor::registry_type_name`].
///
/// It is `Settings` for a type of org settings, whose one component is named by
/// [`TypeDescriptor::settings_member`], including `IndustriesManufacturingSettings`, although
/// the registry lists a type of that name; the type of the same name for another component the
/// registry lists, and the child type for a type that reads the document of a child type. It
/// is `None` for a type that has no document of its own, and for a component the registry
/// does not list.
///
/// The type returned is not always the one a manifest names. A child type that is
/// [`unaddressable_without_parent`](RegisteredType::unaddressable_without_parent), such as
/// `CustomFieldTranslation`, is deployed and retrieved only with its parent, which
/// [`parent_of`] returns and a manifest names.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "settings")] {
/// use busbar_sf_types::descriptor::Described;
/// use busbar_sf_types::registry;
/// use busbar_sf_types::settings::org_settings::SecuritySettings;
///
/// let descriptor = SecuritySettings::DESCRIPTOR;
/// let entry = registry::type_of(descriptor).expect("the registry lists Settings");
/// let member = descriptor.settings_member().expect("SecuritySettings is a settings type");
/// let suffix = entry.suffix().expect("Settings has a suffix");
/// assert_eq!(entry.name(), "Settings");
/// assert_eq!(
///     format!("{}/{member}.{suffix}", entry.directory_name()),
///     "settings/Security.settings"
/// );
/// # }
/// ```
#[must_use]
pub fn type_of(descriptor: &TypeDescriptor) -> Option<&'static RegisteredType> {
    type_named(descriptor.registry_type_name()?)
}

/// Returns the type whose [id](RegisteredType::id) is `id`, such as `apexclass` or the child
/// type `customfield`.
///
/// The id is matched exactly. Ids are unique across the top-level types and the child types.
#[must_use]
pub fn type_with_id(id: &str) -> Option<&'static RegisteredType> {
    let index = by_id();
    let found = index.binary_search_by(|entry| entry.id().cmp(id)).ok()?;
    Some(index[found])
}

/// Every top-level type and child type, sorted by id; built on first use.
fn by_id() -> &'static [&'static RegisteredType] {
    static INDEX: OnceLock<Box<[&'static RegisteredType]>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut all: Vec<&'static RegisteredType> = types()
            .iter()
            .flat_map(|parent| std::iter::once(parent).chain(parent.children()))
            .collect();
        all.sort_by_key(|entry| entry.id());
        all.into_boxed_slice()
    })
}

/// Returns the type that the registry's suffix index gives for `suffix`, such as `ApexClass`
/// for `cls`, without the dot.
///
/// When the top-level index has no entry for the suffix, the child types' indexes are tried,
/// so `field` is the child type `CustomField`. Several types may share a suffix; the index
/// names one of them.
///
/// The indexes hold the [legacy suffix](RegisteredType::legacy_suffix) of a type beside its
/// suffix, so a legacy suffix gives its type too: `custompageweblink` is `CustomPageWebLink`,
/// as `weblink` is, and `indexe` is the child type `Index`, as `index` is. The type is written
/// with [`suffix`](RegisteredType::suffix), whichever suffix found it.
#[must_use]
pub fn type_with_suffix(suffix: &str) -> Option<&'static RegisteredType> {
    let name =
        indexed(&table::SUFFIXES, suffix).or_else(|| indexed(&table::CHILD_SUFFIXES, suffix))?;
    type_named(name)
}

fn indexed(table: &'static [(&'static str, &'static str)], suffix: &str) -> Option<&'static str> {
    let index = table
        .binary_search_by(|(candidate, _)| (*candidate).cmp(suffix))
        .ok()?;
    Some(table[index].1)
}

/// Returns the top-level types whose files live in `directory_name`, such as `classes`, in the
/// order of [`types`].
pub fn types_in(directory_name: &str) -> impl Iterator<Item = &'static RegisteredType> + use<'_> {
    types()
        .iter()
        .filter(move |entry| entry.directory_name() == directory_name)
}

/// Returns the type that the registry requires to reside in a directory named
/// `directory_name`, such as `CustomObject` for `objects`.
///
/// The directory name is matched exactly, in its own case.
#[must_use]
pub fn strict_directory(directory_name: &str) -> Option<&'static RegisteredType> {
    types()
        .iter()
        .find(|entry| entry.strict_directory_name() && entry.directory_name() == directory_name)
}

/// Returns the top-level type that holds `child` among its
/// [children](RegisteredType::children), such as `CustomObject` for `CustomField`.
///
/// A top-level type has no parent.
#[must_use]
pub fn parent_of(child: &RegisteredType) -> Option<&'static RegisteredType> {
    types().iter().find(|parent| {
        parent
            .children()
            .iter()
            .any(|candidate| candidate.name() == child.name())
    })
}
