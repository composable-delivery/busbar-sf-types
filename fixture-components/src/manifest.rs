//! The `package.xml` that names every component.

use std::collections::BTreeMap;
use std::path::PathBuf;

use busbar_sf_types::packaging::packages::{Package, PackageTypeMembers};
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::API_VERSION;

use crate::component_file::{Component, ComponentFile};
use crate::error::Error;

/// The path of the manifest in the directory.
const MANIFEST_PATH: &str = "package.xml";

/// Returns the manifest that lists `components`, with its types and the members of each
/// sorted, at [`API_VERSION`].
#[must_use]
pub fn built_manifest(components: &[Component]) -> Package {
    let mut members: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for component in components {
        members
            .entry(component.manifest_type())
            .or_default()
            .push(component.member().to_owned());
    }
    let types = members
        .into_iter()
        .map(|(name, mut members)| {
            members.sort();
            PackageTypeMembers {
                members,
                name: name.to_owned(),
            }
        })
        .collect();
    Package {
        types,
        version: API_VERSION.to_owned(),
        ..Package::default()
    }
}

/// Returns the file `package.xml` that lists `components`.
///
/// # Errors
///
/// Returns [`Error::ManifestXml`] when the manifest does not serialize.
pub fn manifest_file(components: &[Component]) -> Result<ComponentFile, Error> {
    let manifest = built_manifest(components);
    let xml = manifest.to_metadata_xml().map_err(Error::ManifestXml)?;
    ComponentFile::new(PathBuf::from(MANIFEST_PATH), xml.into_bytes())
}
