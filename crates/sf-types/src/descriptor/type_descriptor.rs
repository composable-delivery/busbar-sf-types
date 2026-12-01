//! [`TypeDescriptor`] and [`TypeKind`].

use super::{FieldDescriptor, TypeRef, VersionRange};
use serde::Serialize;

/// The description of one generated type: its names, kind, module, feature, bases, fields and
/// the API versions that declare it.
///
/// A descriptor is reached from the type through [`Described::DESCRIPTOR`](super::Described)
/// or from a Salesforce name through [`Catalog::types_named`](super::Catalog::types_named).
/// Descriptors are `static` data. The generated ones are this crate's; a test or a dependent
/// crate describes a type of its own with [`new`](Self::new) and the `with_` methods, as the
/// sObject descriptors are built.
///
/// The [`fields`](Self::fields) are every field of the generated struct, in declaration order,
/// including those merged in from the [`bases`](Self::bases): a type written in TypeScript as
/// `Metadata & { ... }` has `Metadata`'s `fullName` as its first field. An enum has no fields;
/// it has [`declared_values`](Self::declared_values), which a struct has none of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct TypeDescriptor {
    pub(crate) rust_name: &'static str,
    pub(crate) salesforce_name: Option<&'static str>,
    pub(crate) kind: TypeKind,
    pub(crate) module: &'static str,
    pub(crate) feature: &'static str,
    pub(crate) bases: &'static [TypeRef],
    pub(crate) fields: &'static [FieldDescriptor],
    pub(crate) declared_values: &'static [&'static str],
    pub(crate) registry_type_name: Option<&'static str>,
    pub(crate) settings_member: Option<&'static str>,
    pub(crate) versions: VersionRange,
    /// The versions of each declared value, in the order of `declared_values`; empty when every
    /// declared value has the versions of the type.
    pub(crate) declared_value_versions: &'static [VersionRange],
}

/// Builds a descriptor in a `const` or `static`.
///
/// [`new`](Self::new) takes the facts every type has; [`bases`](Self::bases),
/// [`fields`](Self::fields) and [`declared_values`](Self::declared_values) start empty,
/// [`registry_type_name`](Self::registry_type_name) and
/// [`settings_member`](Self::settings_member) start as `None`,
/// [`versions`](Self::versions) starts as the last of the
/// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) alone, and each has a `with_`.
///
/// # Examples
///
/// This compiles as a separate crate, as a test's mock of a metadata type does:
///
/// ```
/// use busbar_sf_types::descriptor::{
///     Described, FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind,
///     TypeDescriptor, TypeKind,
/// };
///
/// struct Widget;
///
/// static FIELDS: [FieldDescriptor; 1] = [FieldDescriptor::new(
///     "full_name",
///     "fullName",
///     Presence::Optional,
///     Multiplicity::One,
///     FieldTarget::Scalar(ScalarKind::String),
/// )];
/// static WIDGET_DESCRIPTOR: TypeDescriptor = TypeDescriptor::new(
///     "Widget",
///     Some("Widget"),
///     TypeKind::MetadataComponent,
///     "tests::widget",
///     "widget",
/// )
/// .with_fields(&FIELDS);
///
/// impl Described for Widget {
///     const DESCRIPTOR: &'static TypeDescriptor = &WIDGET_DESCRIPTOR;
/// }
///
/// assert_eq!(Widget::DESCRIPTOR.salesforce_name(), Some("Widget"));
/// assert!(Widget::DESCRIPTOR.field("fullName").is_some());
/// ```
impl TypeDescriptor {
    /// Returns the descriptor of the Rust type `rust_name` (Salesforce name
    /// `salesforce_name`) of `kind`, in `module` behind `feature`, with no base and no
    /// field.
    #[must_use]
    pub const fn new(
        rust_name: &'static str,
        salesforce_name: Option<&'static str>,
        kind: TypeKind,
        module: &'static str,
        feature: &'static str,
    ) -> Self {
        Self {
            rust_name,
            salesforce_name,
            kind,
            module,
            feature,
            bases: &[],
            fields: &[],
            declared_values: &[],
            registry_type_name: None,
            settings_member: None,
            versions: VersionRange::LATEST_ONLY,
            declared_value_versions: &[],
        }
    }

    /// Sets [`versions`](Self::versions).
    #[must_use]
    pub const fn with_versions(self, versions: VersionRange) -> Self {
        Self { versions, ..self }
    }

    /// Sets the versions of each declared value, in the order of
    /// [`declared_values`](Self::declared_values), which
    /// [`declared_value_versions`](Self::declared_value_versions) returns. Without it, every
    /// declared value has the [`versions`](Self::versions) of the type.
    ///
    /// # Panics
    ///
    /// Panics when `versions` does not have one range for each of the
    /// [`declared_values`](Self::declared_values), which are set first. For a descriptor built
    /// in a `const` or a `static`, that is a compile error.
    #[must_use]
    pub const fn with_declared_value_versions(self, versions: &'static [VersionRange]) -> Self {
        assert!(
            versions.len() == self.declared_values.len(),
            "each declared value has one version range"
        );
        Self {
            declared_value_versions: versions,
            ..self
        }
    }

    /// Sets [`bases`](Self::bases).
    #[must_use]
    pub const fn with_bases(self, bases: &'static [TypeRef]) -> Self {
        Self { bases, ..self }
    }

    /// Sets [`fields`](Self::fields).
    #[must_use]
    pub const fn with_fields(self, fields: &'static [FieldDescriptor]) -> Self {
        Self { fields, ..self }
    }

    /// Sets [`declared_values`](Self::declared_values).
    #[must_use]
    pub const fn with_declared_values(self, declared_values: &'static [&'static str]) -> Self {
        Self {
            declared_values,
            ..self
        }
    }

    /// Sets [`registry_type_name`](Self::registry_type_name) to `name`.
    #[must_use]
    pub const fn with_registry_type_name(self, name: &'static str) -> Self {
        Self {
            registry_type_name: Some(name),
            ..self
        }
    }

    /// Sets [`settings_member`](Self::settings_member) to `member`.
    ///
    /// # Panics
    ///
    /// Panics when the [`kind`](Self::kind) is not [`TypeKind::Settings`]. For a descriptor
    /// built in a `const` or a `static`, that is a compile error.
    #[must_use]
    pub const fn with_settings_member(self, member: &'static str) -> Self {
        assert!(
            matches!(self.kind, TypeKind::Settings),
            "only a settings type has a member"
        );
        Self {
            settings_member: Some(member),
            ..self
        }
    }
}

impl TypeDescriptor {
    /// Returns the name of the Rust type, such as `ApexTrigger`.
    #[must_use]
    pub const fn rust_name(&self) -> &'static str {
        self.rust_name
    }

    /// Returns the name Salesforce gives the type, such as `ApexTrigger` or `FlowStart`.
    ///
    /// This is the name the TypeScript declaration uses, which is the Metadata API or Tooling
    /// API type name. It is `None` for a struct generated from an inline object type written
    /// inside another declaration, which Salesforce does not name.
    #[must_use]
    pub const fn salesforce_name(&self) -> Option<&'static str> {
        self.salesforce_name
    }

    /// Returns what kind of Salesforce type this is.
    #[must_use]
    pub const fn kind(&self) -> TypeKind {
        self.kind
    }

    /// Returns the path, inside the crate, of the module that defines the type, such as
    /// `metadata::apex`.
    ///
    /// The module's [`ModuleDescriptor`](super::ModuleDescriptor) is
    /// [`Catalog::module`](super::Catalog::module) of this path. The module is chosen by
    /// which components use the type and can change between releases; the
    /// [`salesforce_name`](Self::salesforce_name) and the crate-root re-export do not.
    #[must_use]
    pub const fn module(&self) -> &'static str {
        self.module
    }

    /// Returns the name of the Cargo feature that compiles the type in, such as `apex`.
    ///
    /// This is the feature the module's items are gated on. When several modules refer to
    /// each other in a cycle they share one feature, and the old feature name of each module
    /// remains in the `[features]` table as a feature that enables the shared one; see
    /// [`FeatureDescriptor`](super::FeatureDescriptor).
    #[must_use]
    pub const fn feature(&self) -> &'static str {
        self.feature
    }

    /// Returns the types this type directly extends, in the order its declaration names them.
    ///
    /// These are the named operands of a TypeScript intersection (`Base & { ... }`) or the
    /// types of an `interface ... extends` clause. The whole chain is reached by following
    /// each base's own `bases`; [`extends`](Self::extends) does that.
    #[must_use]
    pub const fn bases(&self) -> &'static [TypeRef] {
        self.bases
    }

    /// Returns every field of the type, in declaration order, the bases' fields first.
    #[must_use]
    pub const fn fields(&self) -> &'static [FieldDescriptor] {
        self.fields
    }

    /// Returns the wire text of each value a [`TypeKind::Enum`] declares, in declaration
    /// order; empty for a type of another kind.
    ///
    /// For a generated enum this is its
    /// [`DeclaredEnum::DECLARED`](crate::declared_enum::DeclaredEnum::DECLARED): the texts a
    /// read gives a variant, compared exactly. A read refuses any other text, and
    /// [`undeclared_values`](super::undeclared_values) reports the elements that hold such
    /// text.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::metadata::apex::ApexCodeUnitStatus;
    ///
    /// assert_eq!(
    ///     ApexCodeUnitStatus::DESCRIPTOR.declared_values(),
    ///     ["Inactive", "Active", "Deleted"]
    /// );
    /// # }
    /// ```
    #[must_use]
    pub const fn declared_values(&self) -> &'static [&'static str] {
        self.declared_values
    }

    /// Returns the API versions in which Salesforce declares the type.
    ///
    /// | Type | Versions |
    /// |---|---|
    /// | a Metadata API type or enum whose history the generator has | the versions, among the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS), in which an org declares it |
    /// | any other generated type, such as the request and reply types of an API | the last supported version alone |
    /// | a type described with [`new`](Self::new) | the last supported version alone, unless [`with_versions`](Self::with_versions) sets them |
    ///
    /// The generator has the history of a type when an org's `describeValueType` replies list
    /// its fields, or its values, at one of the supported versions.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::metadata::apex::ApexClass;
    /// use busbar_sf_types::SUPPORTED_API_VERSIONS;
    ///
    /// assert_eq!(ApexClass::DESCRIPTOR.versions(), SUPPORTED_API_VERSIONS);
    /// # }
    /// ```
    #[must_use]
    pub const fn versions(&self) -> VersionRange {
        self.versions
    }

    /// Returns the API versions in which Salesforce declares each of the
    /// [`declared_values`](Self::declared_values), in the same order; empty for a type that
    /// declares no value.
    ///
    /// A value's versions are found as the type's [`versions`](Self::versions) are.
    pub fn declared_value_versions(&self) -> impl ExactSizeIterator<Item = VersionRange> {
        let (versions, declared_values) = (self.versions, self.declared_value_versions);
        (0..self.declared_values.len())
            .map(move |index| declared_values.get(index).copied().unwrap_or(versions))
    }

    /// Returns the API versions in which Salesforce declares the value whose wire text is
    /// `value`, or `None` when it is not one of the
    /// [`declared_values`](Self::declared_values).
    #[must_use]
    pub fn value_versions(&self, value: &str) -> Option<VersionRange> {
        let index = self
            .declared_values
            .iter()
            .position(|declared| *declared == value)?;
        Some(
            self.declared_value_versions
                .get(index)
                .copied()
                .unwrap_or(self.versions),
        )
    }

    /// Returns the name of the type of the source-deploy-retrieve registry whose entry
    /// describes the document of this type: its directory and its file suffix.
    ///
    /// | Type | Name |
    /// |---|---|
    /// | a [`TypeKind::Settings`] type, such as `SecuritySettings` | `Settings` |
    /// | a [`TypeKind::MetadataComponent`] the registry lists, such as `ApexClass` or `IndustriesManufacturingSettings` | the type's own [`salesforce_name`](Self::salesforce_name) |
    /// | a type that reads the document of a child type, such as the type of `CustomFieldTranslation` | the child type's name |
    /// | any other type | `None` |
    ///
    /// This is not always the type a manifest (`package.xml`) names. A child type whose
    /// registry entry is `unaddressable_without_parent()`, such as `CustomFieldTranslation`,
    /// is deployed and retrieved only with its parent, and a manifest names the parent,
    /// `CustomObjectTranslation`, which the function `registry::parent_of` returns.
    ///
    /// The name is data the generator wrote from the registry, so it is the same whether or
    /// not the Cargo feature `registry` is enabled. With that feature, the function
    /// `registry::type_of` returns the registry's entry of this name, which has the directory
    /// and the file suffix.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "settings")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::settings::org_settings::SecuritySettings;
    ///
    /// let security = SecuritySettings::DESCRIPTOR;
    /// assert_eq!(security.registry_type_name(), Some("Settings"));
    /// assert_eq!(security.settings_member(), Some("Security"));
    /// # }
    /// ```
    #[must_use]
    pub const fn registry_type_name(&self) -> Option<&'static str> {
        self.registry_type_name
    }

    /// Returns the name of the one component of a [`TypeKind::Settings`] type, such as
    /// `Security` for `SecuritySettings`; `None` for a type of another kind.
    ///
    /// It is the member a `package.xml` lists under the type `Settings` and the name of the
    /// component's file, `settings/Security.settings`. The root element of that file is this
    /// name followed by `Settings`, which is the type's
    /// [`salesforce_name`](Self::salesforce_name).
    #[must_use]
    pub const fn settings_member(&self) -> Option<&'static str> {
        self.settings_member
    }

    /// Returns the field whose name on the wire (in JSON and in Metadata API XML) is
    /// `wire_name`, such as `fullName`.
    #[must_use]
    pub fn field(&self, wire_name: &str) -> Option<&'static FieldDescriptor> {
        self.fields
            .iter()
            .find(|field| field.wire_name() == wire_name)
    }

    /// Returns whether `ancestor` is one of this type's bases, directly or through the bases'
    /// own bases.
    ///
    /// A type does not extend itself.
    #[must_use]
    pub fn extends(&self, ancestor: &TypeDescriptor) -> bool {
        self.bases.iter().any(|base| {
            let base = base.get();
            (base.module == ancestor.module && base.rust_name == ancestor.rust_name)
                || base.extends(ancestor)
        })
    }

    /// Returns the descriptors of the types this type's fields hold, one per field that holds
    /// a generated type, in field order.
    ///
    /// These are the containment edges from this type; a type held by two fields appears
    /// twice.
    pub fn field_types(&self) -> impl Iterator<Item = &'static TypeDescriptor> {
        self.fields.iter().filter_map(FieldDescriptor::target_type)
    }
}

/// What kind of Salesforce type a generated type is.
///
/// The generator decides the kind from the TypeScript declarations and the source-deploy-retrieve
/// registry: a struct is a metadata component when its chain of bases reaches the declaration
/// named `Metadata`, unless the generator's list of abstract metadata bases names it, and a
/// metadata component is a [`Settings`](Self::Settings) type when its name ends in `Settings`
/// and the registry lists no type of that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TypeKind {
    /// A Metadata API component, deployed and retrieved on its own and named by its
    /// `fullName`: a struct whose bases reach `Metadata`, that is not an abstract base, and
    /// that is not a [`Settings`](Self::Settings) type. It implements
    /// [`component::MetadataType`](crate::component::MetadataType).
    ///
    /// A component may have subtypes: `MutingPermissionSet` extends `PermissionSet`, and
    /// `DashboardFolder`, declared as `type DashboardFolder = Folder`, extends `Folder`; each
    /// is a component. Each subtype holds the component's fields, merged in, and names it in
    /// its [`bases`](TypeDescriptor::bases); the types that extend a component are the
    /// descriptors of the [`Catalog`](super::Catalog) whose
    /// [`extends`](TypeDescriptor::extends) is true for it.
    MetadataComponent,
    /// A Metadata API component that holds one area of org settings, such as
    /// `SecuritySettings`: a metadata component whose name ends in `Settings` and that the
    /// registry lists only under its type `Settings`, extended or not. An org has one
    /// component of the type, named by
    /// [`settings_member`](TypeDescriptor::settings_member).
    ///
    /// A type whose name ends in `Settings` and that the registry lists by that name, such as
    /// `IndustriesManufacturingSettings` or `LeadConvertSettings`, has a directory and a file
    /// suffix of its own and is a [`MetadataComponent`](Self::MetadataComponent).
    Settings,
    /// An abstract base: a type Salesforce declares only so that other metadata types can
    /// extend it, such as `Metadata`, `MetadataWithContent`, `RoleOrTerritory` or
    /// `SharingBaseRule`. Nothing of that type alone is deployed or retrieved, so it does not
    /// implement [`component::MetadataType`](crate::component::MetadataType); its fields are
    /// merged into the types that extend it. Being extended does not make a type a base: the
    /// generator lists the abstract bases by name.
    MetadataBase,
    /// A struct that appears only inside other types, such as `FlowStart` inside `Flow`: its
    /// bases do not reach `Metadata`, and it has no name of its own in a deployment.
    NestedValue,
    /// An enum generated from a union of string literals, such as `FieldType`.
    Enum,
    /// A JSON record of a Tooling API object or a packaging request, such as `Package2`,
    /// declared by the `@salesforce/packaging` package, whether or not another record extends
    /// it.
    ToolingRecord,
    /// A lookup table over other types, such as `ApiSchemaTypes`, which has one field for
    /// each type of `@salesforce/types`, typed by that type. No Salesforce API sends or
    /// receives it; software that walks every type of the [`Catalog`](super::Catalog), such as
    /// a schema generator, skips it. It lives in a module of its own, behind a feature that
    /// enables every feature its fields need.
    Index,
}

impl TypeKind {
    /// Returns whether a type of this kind is a Metadata API component, one that a
    /// `package.xml` can name: [`MetadataComponent`](Self::MetadataComponent) and
    /// [`Settings`](Self::Settings).
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::TypeKind;
    ///
    /// assert!(TypeKind::MetadataComponent.is_metadata_component());
    /// assert!(TypeKind::Settings.is_metadata_component());
    /// assert!(!TypeKind::NestedValue.is_metadata_component());
    /// assert!(!TypeKind::MetadataBase.is_metadata_component());
    /// ```
    #[must_use]
    pub const fn is_metadata_component(self) -> bool {
        matches!(self, Self::MetadataComponent | Self::Settings)
    }
}
