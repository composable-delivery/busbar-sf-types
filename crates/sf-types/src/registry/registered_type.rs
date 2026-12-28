//! [`RegisteredType`]: one entry of [the registry](crate#terms).

use super::{Adapter, Decomposition, Recomposition, Transformer, Transport};
use crate::descriptor::TypeDescriptor;

/// One metadata type of the registry: a top-level type or a child type.
///
/// The accessors are named after the fields of the registry file. An optional field that the
/// file leaves out is `None`, and an optional flag that it leaves out has the registry's
/// default: `false`, except [`is_addressable`](Self::is_addressable), which is `true`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegisteredType {
    id: &'static str,
    name: &'static str,
    directory_name: &'static str,
    suffix: Option<&'static str>,
    meta_file_suffix: Option<&'static str>,
    legacy_suffix: Option<&'static str>,
    in_folder: bool,
    strict_directory_name: bool,
    version_separator: Option<&'static str>,
    ignore_parsed_full_name: bool,
    folder_content_type: Option<&'static str>,
    folder_type: Option<&'static str>,
    xml_element_name: Option<&'static str>,
    unique_id_element: Option<&'static str>,
    is_addressable: bool,
    unaddressable_without_parent: bool,
    supports_wildcard_and_name: bool,
    supports_partial_delete: bool,
    alias_for: Option<&'static str>,
    ignore_parent_name: bool,
    children: &'static [RegisteredType],
    adapter: Adapter,
    transformer: Option<Transformer>,
    decomposition: Option<Decomposition>,
    recomposition: Option<Recomposition>,
    transport: Option<Transport>,
    exclude_from_manifest: bool,
    enrichment: Option<Enrichment>,
}

/// The constructor and the `with_` methods the generated table is written with.
impl RegisteredType {
    pub(super) const fn new(
        id: &'static str,
        name: &'static str,
        directory_name: &'static str,
    ) -> Self {
        Self {
            id,
            name,
            directory_name,
            suffix: None,
            meta_file_suffix: None,
            legacy_suffix: None,
            in_folder: false,
            strict_directory_name: false,
            version_separator: None,
            ignore_parsed_full_name: false,
            folder_content_type: None,
            folder_type: None,
            xml_element_name: None,
            unique_id_element: None,
            is_addressable: true,
            unaddressable_without_parent: false,
            supports_wildcard_and_name: false,
            supports_partial_delete: false,
            alias_for: None,
            ignore_parent_name: false,
            children: &[],
            adapter: Adapter::Default,
            transformer: None,
            decomposition: None,
            recomposition: None,
            transport: None,
            exclude_from_manifest: false,
            enrichment: None,
        }
    }

    pub(super) const fn with_suffix(mut self, suffix: &'static str) -> Self {
        self.suffix = Some(suffix);
        self
    }

    pub(super) const fn with_meta_file_suffix(mut self, suffix: &'static str) -> Self {
        self.meta_file_suffix = Some(suffix);
        self
    }

    pub(super) const fn with_legacy_suffix(mut self, suffix: &'static str) -> Self {
        self.legacy_suffix = Some(suffix);
        self
    }

    pub(super) const fn with_in_folder(mut self, in_folder: bool) -> Self {
        self.in_folder = in_folder;
        self
    }

    pub(super) const fn with_strict_directory_name(mut self, strict: bool) -> Self {
        self.strict_directory_name = strict;
        self
    }

    pub(super) const fn with_version_separator(mut self, separator: &'static str) -> Self {
        self.version_separator = Some(separator);
        self
    }

    pub(super) const fn with_ignore_parsed_full_name(mut self, ignore: bool) -> Self {
        self.ignore_parsed_full_name = ignore;
        self
    }

    pub(super) const fn with_folder_content_type(mut self, id: &'static str) -> Self {
        self.folder_content_type = Some(id);
        self
    }

    pub(super) const fn with_folder_type(mut self, id: &'static str) -> Self {
        self.folder_type = Some(id);
        self
    }

    pub(super) const fn with_xml_element_name(mut self, name: &'static str) -> Self {
        self.xml_element_name = Some(name);
        self
    }

    pub(super) const fn with_unique_id_element(mut self, name: &'static str) -> Self {
        self.unique_id_element = Some(name);
        self
    }

    pub(super) const fn with_is_addressable(mut self, addressable: bool) -> Self {
        self.is_addressable = addressable;
        self
    }

    pub(super) const fn with_unaddressable_without_parent(mut self, unaddressable: bool) -> Self {
        self.unaddressable_without_parent = unaddressable;
        self
    }

    pub(super) const fn with_supports_wildcard_and_name(mut self, supports: bool) -> Self {
        self.supports_wildcard_and_name = supports;
        self
    }

    pub(super) const fn with_supports_partial_delete(mut self, supports: bool) -> Self {
        self.supports_partial_delete = supports;
        self
    }

    pub(super) const fn with_alias_for(mut self, id: &'static str) -> Self {
        self.alias_for = Some(id);
        self
    }

    pub(super) const fn with_ignore_parent_name(mut self, ignore: bool) -> Self {
        self.ignore_parent_name = ignore;
        self
    }

    pub(super) const fn with_children(mut self, children: &'static [RegisteredType]) -> Self {
        self.children = children;
        self
    }

    pub(super) const fn with_adapter(mut self, adapter: Adapter) -> Self {
        self.adapter = adapter;
        self
    }

    pub(super) const fn with_transformer(mut self, transformer: Transformer) -> Self {
        self.transformer = Some(transformer);
        self
    }

    pub(super) const fn with_decomposition(mut self, decomposition: Decomposition) -> Self {
        self.decomposition = Some(decomposition);
        self
    }

    pub(super) const fn with_recomposition(mut self, recomposition: Recomposition) -> Self {
        self.recomposition = Some(recomposition);
        self
    }

    pub(super) const fn with_transport(mut self, transport: Transport) -> Self {
        self.transport = Some(transport);
        self
    }

    pub(super) const fn with_exclude_from_manifest(mut self, exclude: bool) -> Self {
        self.exclude_from_manifest = exclude;
        self
    }

    pub(super) const fn with_enrichment(mut self, enrichment: Enrichment) -> Self {
        self.enrichment = Some(enrichment);
        self
    }
}

impl RegisteredType {
    /// Returns the type's identifier, usually its name in lower case, such as `apexclass`.
    #[must_use]
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Returns the Metadata API name, such as `ApexClass`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the name of the directory the components are stored in, such as `classes`.
    #[must_use]
    pub const fn directory_name(&self) -> &'static str {
        self.directory_name
    }

    /// Returns the file suffix without the dot, such as `cls`, or `None` for a type whose files
    /// have varying extensions.
    #[must_use]
    pub const fn suffix(&self) -> Option<&'static str> {
        self.suffix
    }

    /// Returns the suffix of the companion metadata file when it is not the default
    /// `-meta.xml`, such as `_meta.json`.
    #[must_use]
    pub const fn meta_file_suffix(&self) -> Option<&'static str> {
        self.meta_file_suffix
    }

    /// Returns an older, mistaken suffix that existing source files of the type may still
    /// have, such as `custompageweblink` for `CustomPageWebLink`.
    ///
    /// A file with this suffix is recognised as a component of the type. A new file is never
    /// given it: source-deploy-retrieve writes a component with [`suffix`](Self::suffix), in
    /// the source format and in the metadata format, and replaces this suffix by that one
    /// when it converts such a file. The exception is a conversion to the source format that
    /// merges into an existing source file, which keeps that file's name, legacy suffix
    /// included. [`type_with_suffix`](super::type_with_suffix) finds the type by either
    /// suffix.
    #[must_use]
    pub const fn legacy_suffix(&self) -> Option<&'static str> {
        self.legacy_suffix
    }

    /// Returns whether the components are stored in folders, such as reports.
    ///
    /// The registry deprecates the flag in favour of [`folder_type`](Self::folder_type).
    #[must_use]
    pub const fn in_folder(&self) -> bool {
        self.in_folder
    }

    /// Returns whether the components must reside in a directory named
    /// [`directory_name`](Self::directory_name).
    #[must_use]
    pub const fn strict_directory_name(&self) -> bool {
        self.strict_directory_name
    }

    /// Returns the character between a component's name and its version number in a full name,
    /// such as `#`.
    #[must_use]
    pub const fn version_separator(&self) -> Option<&'static str> {
        self.version_separator
    }

    /// Returns whether the full name parsed from a file's path is ignored and the type's name
    /// is used instead.
    #[must_use]
    pub const fn ignore_parsed_full_name(&self) -> bool {
        self.ignore_parsed_full_name
    }

    /// Returns, for a folder type, the [id](Self::id) of the type whose components it holds.
    #[must_use]
    pub const fn folder_content_type(&self) -> Option<&'static str> {
        self.folder_content_type
    }

    /// Returns, for a type stored in folders, the [id](Self::id) of its folder type.
    #[must_use]
    pub const fn folder_type(&self) -> Option<&'static str> {
        self.folder_type
    }

    /// Returns the name of the XML element that holds the type in its parent's file.
    #[must_use]
    pub const fn xml_element_name(&self) -> Option<&'static str> {
        self.xml_element_name
    }

    /// Returns the name of the XML element or attribute that identifies a component when its
    /// file is parsed.
    #[must_use]
    pub const fn unique_id_element(&self) -> Option<&'static str> {
        self.unique_id_element
    }

    /// Returns whether the Metadata API addresses the type, so a manifest may list it.
    ///
    /// The registry's default, `true`, applies when its file does not say.
    #[must_use]
    pub const fn is_addressable(&self) -> bool {
        self.is_addressable
    }

    /// Returns whether a component can be deployed or retrieved only with its parent.
    #[must_use]
    pub const fn unaddressable_without_parent(&self) -> bool {
        self.unaddressable_without_parent
    }

    /// Returns whether a manifest may list both the wildcard and names of this type.
    #[must_use]
    pub const fn supports_wildcard_and_name(&self) -> bool {
        self.supports_wildcard_and_name
    }

    /// Returns whether a component made of several files can be deleted in part.
    #[must_use]
    pub const fn supports_partial_delete(&self) -> bool {
        self.supports_partial_delete
    }

    /// Returns the [id](Self::id) of the type to use whenever this one is requested.
    #[must_use]
    pub const fn alias_for(&self) -> Option<&'static str> {
        self.alias_for
    }

    /// Returns whether the parent's name is left out of the full name of a child component.
    #[must_use]
    pub const fn ignore_parent_name(&self) -> bool {
        self.ignore_parent_name
    }

    /// Returns the child types, sorted by name; empty when the type has none.
    #[must_use]
    pub const fn children(&self) -> &'static [RegisteredType] {
        self.children
    }

    /// Returns the [`Adapter`] of the type, [`Adapter::Default`] when the registry gives the
    /// type no strategies.
    #[must_use]
    pub const fn adapter(&self) -> Adapter {
        self.adapter
    }

    /// Returns the [`Transformer`] of the type, when the registry names one.
    #[must_use]
    pub const fn transformer(&self) -> Option<Transformer> {
        self.transformer
    }

    /// Returns the [`Decomposition`] of the type, when the registry names one.
    #[must_use]
    pub const fn decomposition(&self) -> Option<Decomposition> {
        self.decomposition
    }

    /// Returns the [`Recomposition`] of the type, when the registry names one.
    #[must_use]
    pub const fn recomposition(&self) -> Option<Recomposition> {
        self.recomposition
    }

    /// Returns the [`Transport`] of the type, when the registry names one.
    #[must_use]
    pub const fn transport(&self) -> Option<Transport> {
        self.transport
    }

    /// Returns whether a manifest leaves the component out, although a deploy or a retrieve
    /// carries its files, because the Metadata API accepts it only as part of its parent.
    #[must_use]
    pub const fn exclude_from_manifest(&self) -> bool {
        self.exclude_from_manifest
    }

    /// Returns, for an enrichment type, what it is attached to.
    #[must_use]
    pub const fn enrichment(&self) -> Option<Enrichment> {
        self.enrichment
    }

    /// Returns the type that [`folder_type`](Self::folder_type) names.
    #[must_use]
    pub fn folder(&self) -> Option<&'static RegisteredType> {
        super::type_with_id(self.folder_type?)
    }

    /// Returns the type that [`folder_content_type`](Self::folder_content_type) names.
    #[must_use]
    pub fn folder_content(&self) -> Option<&'static RegisteredType> {
        super::type_with_id(self.folder_content_type?)
    }

    /// Returns the type that [`alias_for`](Self::alias_for) names.
    #[must_use]
    pub fn alias(&self) -> Option<&'static RegisteredType> {
        super::type_with_id(self.alias_for?)
    }

    /// Returns the descriptor of the generated type of this name, when the crate has one.
    ///
    /// The type must be a [metadata component](crate::descriptor::TypeKind::is_metadata_component)
    /// whose Cargo feature is enabled; see [`catalog`](crate::descriptor::catalog).
    #[must_use]
    pub fn descriptor(&self) -> Option<&'static TypeDescriptor> {
        crate::descriptor::catalog()
            .types_named(self.name)
            .find(|descriptor| descriptor.kind().is_metadata_component())
    }

    /// Returns the URL of the page of the
    /// [Metadata API Developer Guide](crate::descriptor::documentation_guide_title) that
    /// documents the type: the page
    /// [`documentation_page_url`](crate::descriptor::documentation_page_url) finds under its
    /// [`name`](Self::name). It is `None` when the guide's index of pages lists none under
    /// that name. Only the `documentation-links` feature has this method.
    ///
    /// The registry has types that no generated type is named for, such as `Settings`, and
    /// this finds their pages too.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::documentation_page_url;
    /// use busbar_sf_types::registry::type_named;
    ///
    /// let settings = type_named("Settings").expect("the registry lists Settings");
    /// assert!(settings.documentation_url().is_some());
    /// assert_eq!(settings.documentation_url(), documentation_page_url("Settings"));
    /// ```
    #[cfg(feature = "documentation-links")]
    #[must_use]
    pub fn documentation_url(&self) -> Option<&'static str> {
        crate::descriptor::documentation_page_url(self.name)
    }
}

/// What an enrichment type is attached to, the `enrichment` of a registered type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Enrichment {
    target_type: &'static str,
    target_directory: &'static str,
    directory: &'static str,
}

impl Enrichment {
    pub(super) const fn new(
        target_type: &'static str,
        target_directory: &'static str,
        directory: &'static str,
    ) -> Self {
        Self {
            target_type,
            target_directory,
            directory,
        }
    }

    /// Returns the name of the type the enrichment is attached to, such as `CustomObject`.
    #[must_use]
    pub const fn target_type(&self) -> &'static str {
        self.target_type
    }

    /// Returns the directory of that type, such as `objects`.
    #[must_use]
    pub const fn target_directory(&self) -> &'static str {
        self.target_directory
    }

    /// Returns the last segment of the enrichment's own directory.
    #[must_use]
    pub const fn directory(&self) -> &'static str {
        self.directory
    }
}
