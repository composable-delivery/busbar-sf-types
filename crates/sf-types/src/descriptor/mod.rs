//! Static descriptions of the generated types: their names, kinds, modules, features and fields.
//!
//! Every type generated from [the declarations](crate#terms) implements [`Described`], whose
//! [`DESCRIPTOR`](Described::DESCRIPTOR) is a [`TypeDescriptor`]: the type's Rust name, its
//! Salesforce name, its [`TypeKind`], the module and Cargo feature that hold it, its direct
//! bases, and one [`FieldDescriptor`] per field. A field's [`FieldTarget`] is either another
//! type's descriptor (through a [`TypeRef`]) or a [`ScalarKind`], so the containment graph
//! between types follows from the field descriptors, and a value can be walked by wire name
//! without knowing its Rust type.
//!
//! [`catalog`] returns the [`Catalog`] of everything compiled in: the descriptors of the types
//! whose feature is enabled, every [`ModuleDescriptor`] and every [`FeatureDescriptor`] of the
//! crate's `[features]` table. All of it is `&'static` data built at compile time; nothing is
//! allocated or registered at run time.
//!
//! The records of [`sobjects`](crate::sobjects) have an
//! [`SObjectDescriptor`](crate::sobjects::SObjectDescriptor) instead.
//!
//! The descriptors state facts only. Grouping, reachability and any other analysis over them
//! belongs to the software that reads them.
//!
//! # Checking a document against a type
//!
//! Three functions check the text of a metadata document against the descriptor of the type
//! it should be, without deserializing it:
//!
//! | Function | Finds |
//! |---|---|
//! | [`undeclared_elements`] | an element that is not a field of its parent's type |
//! | [`undeclared_values`] | an element whose text is not a value of the enum its field holds |
//! | [`nil_required_elements`] | an element that states `xsi:nil="true"` in a field that cannot be without a value |
//!
//! Each returns its findings in document order, with the path of each element. A typed read
//! makes the three checks in one scan before it deserializes, and refuses a document for the
//! first kind of finding it holds, with the [`XmlError`](crate::traits::XmlError) variant
//! `Undeclared`, `UndeclaredValues` or `NilRequired`. All three read the text under
//! [`Limits::DEFAULT`](crate::document::Limits::DEFAULT), accept at most
//! [`UNDECLARED_MAX_DEPTH`] open elements and names of at most [`UNDECLARED_MAX_NAME_LEN`]
//! bytes, and return at most [`UNDECLARED_MAX_REPORTED`] findings.
//!
//! With the `api-versions` feature, `undeclared_elements_at` and `undeclared_values_at` make
//! the first two checks for an `ApiVersion`, so that an element or value an org declares only
//! at another version is found; `ApiVersion`, `VersionRange` and `MemberVersions` state the
//! versions of a type, field or value.
//!
//! With the `scratch-org-requirements` feature, `TypeDescriptor::scratch_org_requirement`
//! states the scratch org features and settings that Salesforce's Metadata Coverage Report
//! names for a Metadata API component, and `ScratchOrgRequirements` unites them over a set of
//! types.
//!
//! With the `declaration-sources` feature, `TypeDescriptor::declared_by`,
//! `TypeDescriptor::field_declaration` and `TypeDescriptor::value_declared_by` state which
//! input of the generator declared a type, a field or an enum value, and `declaration_inputs`
//! lists the inputs with the name and version of each package.
//!
//! With the `documentation-links` feature, `TypeDescriptor::documentation_url` and
//! `documentation_page_url` give the URL of the page of the Metadata API Developer Guide that
//! documents a type, and `documentation_guide_title` the title of the guide.
//!
//! [`settings_types`] lists every settings type the crate generates, whether or not its
//! Cargo feature is enabled, and [`settings_type`] finds one by its name.
//!
//! With the `metadata_api` and `registry` features, `OrgSupport` reads the results of one org
//! to `describeMetadata` and to `listMetadata` for `Settings`, and states for a type whether
//! the org declares it (`Support`) and which types of a set it does not. A folder type is
//! judged by the type whose components it holds.
//!
//! ```
//! # #[cfg(feature = "apex")] {
//! use busbar_sf_types::descriptor::{undeclared_elements, undeclared_values, Described};
//! use busbar_sf_types::metadata::apex::ApexClass;
//!
//! let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
//!     <apiVersion>66.0</apiVersion>
//!     <status>Retired</status>
//!     <packageName>unknown</packageName>
//! </ApexClass>"#;
//!
//! let elements = undeclared_elements(ApexClass::DESCRIPTOR, xml)?;
//! assert_eq!(elements[0].path(), "ApexClass/packageName");
//! let values = undeclared_values(ApexClass::DESCRIPTOR, xml)?;
//! assert_eq!(values[0].path(), "ApexClass/status");
//! # }
//! # Ok::<(), busbar_sf_types::traits::XmlError>(())
//! ```

mod catalog;
#[cfg(feature = "declaration-sources")]
mod declarations;
mod described;
#[cfg(feature = "documentation-links")]
mod documentation;
mod feature_descriptor;
mod field_descriptor;
mod module_descriptor;
#[cfg(all(feature = "metadata_api", feature = "registry"))]
mod org_support;
#[cfg(feature = "scratch-org-requirements")]
mod requirements;
mod settings_types;
mod type_descriptor;
mod type_ref;
mod undeclared;
#[cfg(feature = "api-versions")]
mod versions;

pub use catalog::{catalog, Catalog};
#[cfg(feature = "declaration-sources")]
pub use declarations::{
    declaration_inputs, Change, DeclarationInput, DeclarationInputKind, DeclarationSource,
    FieldDeclaration, OmissionBasis, Revision,
};
#[cfg(feature = "declaration-sources")]
pub(crate) use declarations::{declaration_statics, TypeDeclaration};
pub use described::Described;
#[cfg(feature = "documentation-links")]
pub(crate) use documentation::documentation_statics;
#[cfg(feature = "documentation-links")]
pub use documentation::{documentation_guide_title, documentation_page_url};
pub use feature_descriptor::FeatureDescriptor;
pub use field_descriptor::{
    FieldDescriptor, FieldTarget, ListSemantics, Multiplicity, Presence, ScalarKind, TextKind,
};
pub use module_descriptor::ModuleDescriptor;
#[cfg(all(feature = "metadata_api", feature = "registry"))]
pub use org_support::{OrgSupport, Support};
#[cfg(feature = "scratch-org-requirements")]
pub(crate) use requirements::requirement_statics;
#[cfg(feature = "scratch-org-requirements")]
pub use requirements::{
    baseline_sources, requirement_sources, RequirementSource, SampleDefinition,
    ScratchOrgRequirement, ScratchOrgRequirements,
};
pub(crate) use settings_types::settings_statics;
pub use settings_types::{settings_type, settings_types, SettingsListing};
pub use type_descriptor::{TypeDescriptor, TypeKind};
pub use type_ref::TypeRef;
pub(crate) use undeclared::{check_declared, message};
pub use undeclared::{
    nil_required_elements, undeclared_elements, undeclared_values, NilRequiredElement,
    UndeclaredElement, UndeclaredValue, UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN,
    UNDECLARED_MAX_REPORTED,
};
#[cfg(feature = "api-versions")]
pub use versions::*;
