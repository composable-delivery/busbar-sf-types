//! [`TypeDescriptor`] and [`TypeKind`].

use super::member_versions::{find, holds, same};
use super::{FieldDescriptor, MemberVersions, TypeRef, VersionRange};
use serde::Serialize;

/// Returns whether no member of `former` is named as a field of `fields` is, in a `const`.
const fn none_is_a_field(former: &[MemberVersions], fields: &[FieldDescriptor]) -> bool {
    let mut former_index = 0;
    while former_index < former.len() {
        let mut field_index = 0;
        while field_index < fields.len() {
            if same(former[former_index].name(), fields[field_index].wire_name()) {
                return false;
            }
            field_index += 1;
        }
        former_index += 1;
    }
    true
}

/// The description of one generated type: its names, kind, module, feature, bases, fields and
/// what is known of the API versions that declare it and its members.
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
    pub(crate) versions: Option<VersionRange>,
    pub(crate) versioned_values: &'static [MemberVersions],
    pub(crate) former_fields: &'static [MemberVersions],
    pub(crate) former_values: &'static [MemberVersions],
}

/// Builds a descriptor in a `const` or `static`.
///
/// [`new`](Self::new) takes the facts every type has; [`bases`](Self::bases),
/// [`fields`](Self::fields), [`declared_values`](Self::declared_values),
/// [`versioned_values`](Self::versioned_values), [`former_fields`](Self::former_fields) and
/// [`former_values`](Self::former_values) start empty,
/// [`registry_type_name`](Self::registry_type_name),
/// [`settings_member`](Self::settings_member) and [`versions`](Self::versions) start as
/// `None`, and each has a `with_`.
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
            versions: None,
            versioned_values: &[],
            former_fields: &[],
            former_values: &[],
        }
    }

    /// Sets [`versions`](Self::versions) to `versions`.
    #[must_use]
    pub const fn with_versions(self, versions: VersionRange) -> Self {
        Self {
            versions: Some(versions),
            ..self
        }
    }

    /// Sets [`bases`](Self::bases).
    #[must_use]
    pub const fn with_bases(self, bases: &'static [TypeRef]) -> Self {
        Self { bases, ..self }
    }

    /// Sets [`fields`](Self::fields).
    ///
    /// # Panics
    ///
    /// Panics when one of the [`former_fields`](Self::former_fields), set before, names a
    /// field of `fields`. For a descriptor built in a `const` or a `static`, that is a compile
    /// error.
    #[must_use]
    pub const fn with_fields(self, fields: &'static [FieldDescriptor]) -> Self {
        assert!(
            none_is_a_field(self.former_fields, fields),
            "a former field is not a field of the type"
        );
        Self { fields, ..self }
    }

    /// Sets [`declared_values`](Self::declared_values).
    ///
    /// # Panics
    ///
    /// Panics when [`versioned_values`](Self::versioned_values) or
    /// [`former_values`](Self::former_values) are already set: both are checked against the
    /// declared values, which are set first. For a descriptor built in a `const` or a
    /// `static`, that is a compile error.
    #[must_use]
    pub const fn with_declared_values(self, declared_values: &'static [&'static str]) -> Self {
        assert!(
            self.versioned_values.is_empty() && self.former_values.is_empty(),
            "the declared values are set before the values with a range and the former values"
        );
        Self {
            declared_values,
            ..self
        }
    }

    /// Sets [`versioned_values`](Self::versioned_values): the declared values that have a
    /// range, each named by its wire text. A declared value that `values` does not name has
    /// no range.
    ///
    /// # Panics
    ///
    /// Panics when `values` names a text that is not one of the
    /// [`declared_values`](Self::declared_values), which are set first. For a descriptor built
    /// in a `const` or a `static`, that is a compile error.
    #[must_use]
    pub const fn with_versioned_values(self, values: &'static [MemberVersions]) -> Self {
        let mut index = 0;
        while index < values.len() {
            assert!(
                holds(self.declared_values, values[index].name()),
                "a value with a range is one of the declared values"
            );
            index += 1;
        }
        Self {
            versioned_values: values,
            ..self
        }
    }

    /// Sets [`former_fields`](Self::former_fields).
    ///
    /// # Panics
    ///
    /// Panics when `fields` names one of the [`fields`](Self::fields). For a descriptor built
    /// in a `const` or a `static`, that is a compile error.
    #[must_use]
    pub const fn with_former_fields(self, fields: &'static [MemberVersions]) -> Self {
        assert!(
            none_is_a_field(fields, self.fields),
            "a former field is not a field of the type"
        );
        Self {
            former_fields: fields,
            ..self
        }
    }

    /// Sets [`former_values`](Self::former_values).
    ///
    /// # Panics
    ///
    /// Panics when `values` names one of the [`declared_values`](Self::declared_values),
    /// which are set first. For a descriptor built in a `const` or a `static`, that is a
    /// compile error.
    #[must_use]
    pub const fn with_former_values(self, values: &'static [MemberVersions]) -> Self {
        let mut index = 0;
        while index < values.len() {
            assert!(
                !holds(self.declared_values, values[index].name()),
                "a former value is not one of the declared values"
            );
            index += 1;
        }
        Self {
            former_values: values,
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

    /// Returns the API versions in which an org is known to declare the type, or `None` when
    /// the type's history is not known.
    ///
    /// | Type | Versions |
    /// |---|---|
    /// | a Metadata API type that an org's replies show absent at one of the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) | the supported versions at which they do not |
    /// | any other generated type: most Metadata API types, every enum, and the request and reply types of every API | `None` |
    /// | a type described with [`new`](Self::new) | `None`, unless [`with_versions`](Self::with_versions) sets them |
    ///
    /// The replies show a type absent at a version when `describeMetadata` lists it at another
    /// version and not at that one, or when `describeValueType` lists its fields at another
    /// version and not at that one. A type that the replies show only as the type of a field
    /// has no range: the field has one. The replies are not a complete list of what an org
    /// declares, so `None` does not say that every version declares the type.
    /// [`undeclared_elements`](super::undeclared_elements) refuses a type at a version only
    /// when its range is `Some` and does not contain the version.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::metadata::apex::ApexClass;
    ///
    /// assert_eq!(ApexClass::DESCRIPTOR.versions(), None);
    /// # }
    /// ```
    #[must_use]
    pub const fn versions(&self) -> Option<VersionRange> {
        self.versions
    }

    /// Returns the [`declared_values`](Self::declared_values) that have a range, each with
    /// the API versions in which an org is known to declare it, in declaration order; empty
    /// when no declared value has one.
    ///
    /// A value has a range when an org's `describeValueType` replies list values for the enum
    /// at one of the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) without it and
    /// list it at another: the range is the supported versions at which they do not show it
    /// absent.
    #[must_use]
    pub const fn versioned_values(&self) -> &'static [MemberVersions] {
        self.versioned_values
    }

    /// Returns the API versions in which an org is known to declare the value whose wire text
    /// is `value`, or `None` when the value's history is not known or `value` is not one of
    /// the [`declared_values`](Self::declared_values).
    ///
    /// It is the range that [`versioned_values`](Self::versioned_values) gives the value.
    /// [`undeclared_values`](super::undeclared_values) refuses a declared value at a version
    /// only when its range is `Some` and does not contain the version.
    #[must_use]
    pub fn value_versions(&self, value: &str) -> Option<VersionRange> {
        find(self.versioned_values, value)
    }

    /// Returns the fields that an org declared in the type at earlier
    /// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) and does not declare at the
    /// last, each with the versions that are known to declare it; empty when none is known.
    ///
    /// None of them is one of the [`fields`](Self::fields): the Rust type cannot hold it.
    /// [`undeclared_elements`](super::undeclared_elements) reports an element named for one at
    /// every version, with these versions as its
    /// [`declared_in`](super::UndeclaredElement::declared_in).
    #[must_use]
    pub const fn former_fields(&self) -> &'static [MemberVersions] {
        self.former_fields
    }

    /// Returns the values that an org declared for the enum at earlier
    /// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) and does not declare at the
    /// last, each with the versions that are known to declare it; empty when none is known.
    ///
    /// None of them is one of the [`declared_values`](Self::declared_values): a read refuses
    /// it. [`undeclared_values`](super::undeclared_values) reports an element that holds one
    /// at every version, with these versions as its
    /// [`declared_in`](super::UndeclaredValue::declared_in).
    #[must_use]
    pub const fn former_values(&self) -> &'static [MemberVersions] {
        self.former_values
    }

    /// The versions of the former field named `wire_name`.
    pub(super) fn former_field(&self, wire_name: &str) -> Option<VersionRange> {
        find(self.former_fields, wire_name)
    }

    /// The versions of the former value whose wire text is `value`.
    pub(super) fn former_value(&self, value: &str) -> Option<VersionRange> {
        find(self.former_values, value)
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
