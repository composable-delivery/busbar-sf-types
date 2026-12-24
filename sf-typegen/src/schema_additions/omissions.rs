//! [`Omissions`]: the hand-maintained file of what real documents hold and no machine source
//! declares.

use super::{AddedType, Element, SchemaAdditions};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// The type name that declares an element as the generated crate's `XsiValue`, which keeps the
/// `xsi:type` and `xsi:nil` attributes and the text of the element.
///
/// An element of this type is declared to the rest of the generator as the XML Schema scalar
/// `anyType`, and is recorded by [`Omissions::xsi_value_elements`].
pub const XSI_VALUE_TYPE: &str = "XsiValue";

/// The `evidence` of an entry that a document of the retrieved fixtures proves.
///
/// The evidence names no document. The crate's `committed_omissions` test searches the
/// retrieve for one that holds what the entry declares, and fails when none does.
pub const RETRIEVE_EVIDENCE: &str = "retrieve";

/// The name of the type as the additions declare it.
fn declared_type(type_name: &str) -> &str {
    if type_name == XSI_VALUE_TYPE {
        "anyType"
    } else {
        type_name
    }
}

/// The types, elements, enumerations and enumeration values that metadata documents hold and
/// neither the TypeScript declarations nor the [`SchemaAdditions`] declare.
///
/// The file is TOML, read by [`from_toml`](Self::from_toml). Each entry is a table of an array
/// named for what it declares, and each has an `evidence` string that says where the thing was
/// observed. The evidence [`RETRIEVE_EVIDENCE`] (`"retrieve"`) says that a document of the
/// retrieved fixtures holds it. It names no document: the crate's `committed_omissions` test
/// searches the retrieve for one that holds what the entry declares, so the file names no
/// component of any org. Any other evidence is the `https` URL of a file, such as one in a
/// public repository, that holds a thing no document of the retrieve holds; no test reads the
/// file the URL names. The generator refuses an entry whose evidence is neither, because the
/// generated declaration table states what each entry rests on.
/// A correction of a type that no document holds states a `reference` in
/// place of an `evidence`, as described below.
///
/// ```toml
/// [[type]]                      # a type no source declares
/// name = "ExampleParameter"
/// base = "Metadata"
/// evidence = "retrieve"
///
/// [[type.element]]              # an element of that type
/// name = "value"
/// type = "int"
/// optional = true
/// list = false
///
/// [[element]]                   # an element a declared type lacks
/// on = "ExampleSettings"
/// name = "enableExample"
/// type = "boolean"
/// optional = true
/// list = false
/// evidence = "https://example.com/project/settings/Example.settings"
///
/// [[enum]]                      # an enumeration no source declares
/// name = "ExampleMode"
/// values = ["Fast", "Slow"]
/// evidence = "retrieve"
///
/// [[enum_value]]                # a value a declared enumeration lacks
/// enum = "ExampleKind"
/// value = "extra"
/// evidence = "retrieve"
///
/// [[correction]]                # an element a source declares with the wrong type
/// on = "ExampleBundle"
/// name = "configs"
/// declared = "string"           # the type the source declares, as it writes it
/// type = "ExampleConfigs"       # the type documents hold
/// optional = true
/// list = false
/// evidence = "retrieve"
/// ```
///
/// The `name` of an element or an attribute, in `[[type.element]]`, `[[type.attribute]]`,
/// `[[element]]` and `[[correction]]`, is an XML name without a colon: it starts with an ASCII
/// letter or `_`, and holds only ASCII letters, digits, `_`, `.` and `-`. The generator refuses
/// any other name, because the XML reader never matches a name with a colon and a name with a
/// space, a quote or `=` is not well-formed XML.
///
/// A `[[correction]]` replaces the type, the optionality and the list shape of a member that
/// a source declares, all three together, by the `type`, `optional` and `list` of the entry.
/// Only `declared` is compared with the source, to detect a source that changed. The change is
/// made to the declared member itself, so every type that extends or intersects the corrected
/// type has the corrected member too; a correction states what the element is wherever it is
/// inherited.
///
/// A `[[correction]]` with `optional = true` whose `type` and `list` are the type and the list
/// shape the source declares only makes the element optional: it corrects a source that
/// declares the element required when documents omit it. The declared type is compared as the
/// generator resolves it, not as text, so `declared = "number"` with `type = "int"` keeps the
/// type of an element that an addition makes an `int`. What proves it is a document that holds
/// an element named for the `on` type without a value of the element (the element is absent,
/// or states `xsi:nil="true"`), and the generator refuses the entry
/// once the source declares the element optional, with `?` or with a `null` or `undefined`
/// alternative.
/// [`DeclarationSources::corrections_that_only_make_optional`](crate::declarations::DeclarationSources::corrections_that_only_make_optional)
/// returns these corrections.
///
/// ```toml
/// [[correction]]                # an element a source wrongly declares required
/// on = "ExampleClass"
/// name = "status"
/// declared = "ExampleStatus"
/// type = "ExampleStatus"
/// optional = true
/// list = false
/// evidence = "retrieve"
/// ```
///
/// A `[[correction]]` of a type that no metadata document holds, such as the argument of an
/// API call, has no document to cite. It states a `reference` in place of `evidence`: the URL
/// of documentation of the service, or of source of a Salesforce client library, that shows the
/// element as the entry declares it. No test reads the page a `reference` names. The crate's
/// `committed_omissions` test requires of each committed entry with a `reference` that it has
/// no `evidence`, that it only makes its element optional, and that the `reference` is an
/// `https` URL.
///
/// ```toml
/// [[correction]]                # an element of a request that callers omit
/// on = "ExampleOptions"
/// name = "mode"
/// declared = "ExampleMode"
/// type = "ExampleMode"
/// optional = true
/// list = false
/// reference = "https://example.com/client/src/options.ts#L10-L18"
/// ```
///
/// A type may also hold members that are XML attributes, as `[[type.attribute]]` tables with
/// a `name`, a `type` and `optional`. An attribute holds text, so its `type` is a scalar that
/// the generator maps to a string. A type with attributes has no `base`. An attribute and an
/// element of one type may have the same name: they are two fields, the attribute serialized
/// as `@name` and the element as `name`, and their Rust names are made distinct.
///
/// ```toml
/// [[type]]
/// name = "ExampleConfig"
/// evidence = "retrieve"
///
/// [[type.attribute]]            # <ExampleConfig targets="...">
/// name = "targets"
/// type = "string"
/// optional = false
/// ```
///
/// An `[[attribute]]` table adds an XML attribute of the root element to a type that a source
/// declares, with the `on` type's name, the attribute's `name`, its scalar `type`, `optional`
/// and an `evidence`. The attribute is generated as the type's first field, before the fields
/// of its bases, because a serializer writes attributes before child elements. The type must be
/// declared as a struct: an omitted type states its own attributes with `[[type.attribute]]`.
///
/// ```toml
/// [[attribute]]                 # <ExampleBundle fqn="...">
/// on = "ExampleBundle"
/// name = "fqn"
/// type = "string"
/// optional = true
/// evidence = "retrieve"
/// ```
///
/// An element, or an element of a type, whose `type` is [`XSI_VALUE_TYPE`] (`"XsiValue"`)
/// is written as the generated crate's `XsiValue`, which keeps the `xsi:type` and `xsi:nil`
/// attributes of the element, and its `list` is `false`. The generated crate compiles
/// `XsiValue` with every Cargo feature that has such an element.
///
/// A `[[settings_member]]` names a component that an org deploys as a member of the type
/// `Settings` although the registry lists a type of the component's name. Without the entry
/// the generator takes the component for one of that registry type, in a directory of its
/// own. The `type` ends in `Settings`, and what proves the entry is a file an org returned in
/// the directory `settings`, named for the member, whose root element is the type.
///
/// ```toml
/// [[settings_member]]           # settings/Example.settings, with the root ExampleSettings
/// type = "ExampleSettings"
/// evidence = "retrieve"
/// ```
///
/// Entries are merged into the declarations by the code that merges [`SchemaAdditions`], after
/// the additions. An entry that the declarations or the additions already declare is refused
/// when the generator merges it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Omissions {
    /// Each type no source declares.
    #[serde(default, rename = "type")]
    pub types: Vec<OmittedType>,
    /// Each element a declared type lacks.
    #[serde(default, rename = "element")]
    pub elements: Vec<OmittedElement>,
    /// Each enumeration no source declares.
    #[serde(default, rename = "enum")]
    pub enums: Vec<OmittedEnum>,
    /// Each value a declared enumeration lacks.
    #[serde(default, rename = "enum_value")]
    pub enum_values: Vec<OmittedEnumValue>,
    /// Each element a source declares with a type other than the one documents hold.
    #[serde(default, rename = "correction")]
    pub corrections: Vec<OmittedCorrection>,
    /// Each XML attribute of the root element of a declared type that no source declares.
    #[serde(default, rename = "attribute")]
    pub attributes: Vec<OmittedDeclaredAttribute>,
    /// Each component an org deploys as a member of `Settings` that the registry lists as a
    /// type of its own.
    #[serde(default, rename = "settings_member")]
    pub settings_members: Vec<OmittedSettingsMember>,
}

/// A component that an org deploys as a member of the type `Settings` and that the registry
/// lists as a type of its own, as an entry of the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedSettingsMember {
    /// The name of the component's type, which ends in `Settings`.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Where an org was observed to return the component in the directory `settings`.
    #[serde(default)]
    pub evidence: String,
}

impl OmittedSettingsMember {
    /// Returns the name that errors give the entry.
    #[must_use]
    pub fn entry(&self) -> String {
        format!("settings member `{}`", self.type_name)
    }
}

/// An XML attribute that a declared type lacks, as an entry of the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedDeclaredAttribute {
    /// The name of the declared type that has the attribute.
    pub on: String,
    /// The attribute's name.
    pub name: String,
    /// An XML Schema scalar name that the generator maps to a string.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Whether the attribute may be absent.
    pub optional: bool,
    /// Where the attribute was observed.
    #[serde(default)]
    pub evidence: String,
}

impl OmittedDeclaredAttribute {
    /// Returns the name that errors give the entry.
    #[must_use]
    pub fn entry(&self) -> String {
        format!("attribute `{}.{}`", self.on, self.name)
    }

    /// Returns the attribute in the form the additions have a member: an element that does not
    /// repeat.
    #[must_use]
    pub fn element(&self) -> Element {
        Element {
            name: self.name.clone(),
            type_name: self.type_name.clone(),
            optional: self.optional,
            list: false,
        }
    }
}

/// A type that no source declares, as an entry of the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedType {
    /// The type's name.
    pub name: String,
    /// The type it extends, if any.
    #[serde(default)]
    pub base: Option<String>,
    /// Its own elements, as `[[type.element]]` tables.
    #[serde(default, rename = "element")]
    pub elements: Vec<Element>,
    /// Its own XML attributes, as `[[type.attribute]]` tables. They are generated before the
    /// elements.
    #[serde(default, rename = "attribute")]
    pub attributes: Vec<OmittedAttribute>,
    /// Where the type was observed.
    #[serde(default)]
    pub evidence: String,
}

/// A member of an omitted type that is an XML attribute of the type's element, as an entry of
/// the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedAttribute {
    /// The attribute's name.
    pub name: String,
    /// An XML Schema scalar name that the generator maps to a string.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Whether the attribute may be absent.
    pub optional: bool,
}

/// An element that a source declares with the wrong type, as an entry of the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedCorrection {
    /// The name of the type that has the element.
    pub on: String,
    /// The element's name.
    pub name: String,
    /// The type the source declares for the element, as the source writes it, such as
    /// `string`.
    pub declared: String,
    /// The type documents hold: an XML Schema scalar name listed in
    /// [`XSD_SCALARS`](super::XSD_SCALARS), or the name of a complex type or an enumeration.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Whether the element may be absent.
    pub optional: bool,
    /// Whether the element repeats.
    pub list: bool,
    /// Where the element was observed with this type, or where it was observed to be absent
    /// when the entry only makes it optional. Empty when the entry
    /// states a [`reference`](Self::reference).
    #[serde(default)]
    pub evidence: String,
    /// The URL of documentation or of client library source that shows the element as the
    /// entry declares it, for a type that no metadata document holds. Empty when the entry
    /// states an [`evidence`](Self::evidence).
    #[serde(default)]
    pub reference: String,
}

/// An element that a declared type lacks, as an entry of the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedElement {
    /// The name of the type that has the element.
    pub on: String,
    /// The element's name.
    pub name: String,
    /// An XML Schema scalar name listed in [`XSD_SCALARS`](super::XSD_SCALARS), or the name of a
    /// complex type or an enumeration.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Whether the element may be absent.
    pub optional: bool,
    /// Whether the element repeats.
    pub list: bool,
    /// Where the element was observed.
    #[serde(default)]
    pub evidence: String,
}

/// An enumeration that no source declares, as an entry of the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedEnum {
    /// The enumeration's name.
    pub name: String,
    /// Its values, in the order they are generated.
    pub values: Vec<String>,
    /// Where the enumeration was observed.
    #[serde(default)]
    pub evidence: String,
}

/// A value that a declared enumeration lacks, as an entry of the omissions file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedEnumValue {
    /// The name of the enumeration that lacks the value.
    #[serde(rename = "enum")]
    pub enum_name: String,
    /// The value, as documents write it.
    pub value: String,
    /// Where the value was observed.
    #[serde(default)]
    pub evidence: String,
}

impl OmittedType {
    /// Returns the name that errors give the entry.
    #[must_use]
    pub fn entry(&self) -> String {
        format!("type `{}`", self.name)
    }
}

impl OmittedAttribute {
    /// Returns the attribute in the form the additions have a member: an element that does not
    /// repeat.
    #[must_use]
    pub fn element(&self) -> Element {
        Element {
            name: self.name.clone(),
            type_name: self.type_name.clone(),
            optional: self.optional,
            list: false,
        }
    }
}

impl OmittedCorrection {
    /// Returns the name that errors give the entry.
    #[must_use]
    pub fn entry(&self) -> String {
        format!("correction `{}.{}`", self.on, self.name)
    }

    /// Returns the element as documents hold it, in the form the additions have it.
    #[must_use]
    pub fn element(&self) -> Element {
        Element {
            name: self.name.clone(),
            type_name: declared_type(&self.type_name).to_owned(),
            optional: self.optional,
            list: self.list,
        }
    }
}

impl OmittedElement {
    /// Returns the name that errors give the entry.
    #[must_use]
    pub fn entry(&self) -> String {
        format!("element `{}.{}`", self.on, self.name)
    }

    /// Returns the element in the form the additions have it.
    #[must_use]
    pub fn element(&self) -> Element {
        Element {
            name: self.name.clone(),
            type_name: declared_type(&self.type_name).to_owned(),
            optional: self.optional,
            list: self.list,
        }
    }
}

impl OmittedEnum {
    /// Returns the name that errors give the entry.
    #[must_use]
    pub fn entry(&self) -> String {
        format!("enumeration `{}`", self.name)
    }
}

impl OmittedEnumValue {
    /// Returns the name that errors give the entry.
    #[must_use]
    pub fn entry(&self) -> String {
        format!("value `{}.{}`", self.enum_name, self.value)
    }
}

/// Why omissions TOML was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum OmissionsReadError {
    /// The text is not TOML, or is not omissions: a key is missing, unknown or of another type.
    #[error("not an omissions file")]
    Toml(#[from] toml_edit::de::Error),
    /// An entry has no `evidence`, or an empty one, and is not a correction that states a
    /// `reference`.
    #[error("{entry} has no evidence")]
    NoEvidence {
        /// The entry, as errors name it.
        entry: String,
    },
}

impl Omissions {
    /// Reads omissions from TOML.
    ///
    /// # Errors
    ///
    /// Returns [`OmissionsReadError::Toml`] for text that is not TOML, has a key that is not a
    /// field of the file, or lacks a required key, and [`OmissionsReadError::NoEvidence`] for
    /// the first entry whose `evidence` is missing or empty, unless it is a correction that
    /// states a `reference`.
    pub fn from_toml(text: &str) -> Result<Self, OmissionsReadError> {
        let omissions: Self = toml_edit::de::from_str(text)?;
        match omissions.entry_without_evidence() {
            Some(entry) => Err(OmissionsReadError::NoEvidence { entry }),
            None => Ok(omissions),
        }
    }

    /// Returns the name of the first entry whose `evidence` is empty or only white space, if
    /// there is one. A correction that states a `reference` is not such an entry.
    #[must_use]
    pub fn entry_without_evidence(&self) -> Option<String> {
        let blank = |evidence: &str| evidence.trim().is_empty();
        self.types
            .iter()
            .find(|entry| blank(&entry.evidence))
            .map(OmittedType::entry)
            .or_else(|| {
                self.elements
                    .iter()
                    .find(|entry| blank(&entry.evidence))
                    .map(OmittedElement::entry)
            })
            .or_else(|| {
                self.enums
                    .iter()
                    .find(|entry| blank(&entry.evidence))
                    .map(OmittedEnum::entry)
            })
            .or_else(|| {
                self.enum_values
                    .iter()
                    .find(|entry| blank(&entry.evidence))
                    .map(OmittedEnumValue::entry)
            })
            .or_else(|| {
                self.corrections
                    .iter()
                    .find(|entry| blank(&entry.evidence) && blank(&entry.reference))
                    .map(OmittedCorrection::entry)
            })
            .or_else(|| {
                self.attributes
                    .iter()
                    .find(|entry| blank(&entry.evidence))
                    .map(OmittedDeclaredAttribute::entry)
            })
            .or_else(|| {
                self.settings_members
                    .iter()
                    .find(|entry| blank(&entry.evidence))
                    .map(OmittedSettingsMember::entry)
            })
    }

    /// Returns each element declared as [`XSI_VALUE_TYPE`], as the name of the type that has it
    /// and the element's name.
    #[must_use]
    pub fn xsi_value_elements(&self) -> BTreeSet<(String, String)> {
        let of_types = self.types.iter().flat_map(|entry| {
            entry
                .elements
                .iter()
                .filter(|element| element.type_name == XSI_VALUE_TYPE)
                .map(|element| (entry.name.clone(), element.name.clone()))
        });
        let of_elements = self
            .elements
            .iter()
            .filter(|entry| entry.type_name == XSI_VALUE_TYPE)
            .map(|entry| (entry.on.clone(), entry.name.clone()));
        let of_corrections = self
            .corrections
            .iter()
            .filter(|entry| entry.type_name == XSI_VALUE_TYPE)
            .map(|entry| (entry.on.clone(), entry.name.clone()));
        of_types.chain(of_elements).chain(of_corrections).collect()
    }

    /// Returns the entries as [`SchemaAdditions`] that hold nothing else, so the code that
    /// merges the additions merges them.
    #[must_use]
    pub fn to_additions(&self) -> SchemaAdditions {
        let mut additions = SchemaAdditions::default();
        for entry in &self.types {
            additions.types.insert(
                entry.name.clone(),
                AddedType {
                    base: entry.base.clone(),
                    elements: entry
                        .attributes
                        .iter()
                        .map(OmittedAttribute::element)
                        .chain(entry.elements.iter().map(|element| Element {
                            type_name: declared_type(&element.type_name).to_owned(),
                            ..element.clone()
                        }))
                        .collect(),
                },
            );
        }
        for entry in &self.elements {
            additions
                .elements
                .entry(entry.on.clone())
                .or_default()
                .push(entry.element());
        }
        for entry in &self.enums {
            additions
                .enums
                .insert(entry.name.clone(), entry.values.clone());
        }
        let mut values: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for entry in &self.enum_values {
            values
                .entry(entry.enum_name.clone())
                .or_default()
                .push(entry.value.clone());
        }
        additions.enum_values = values;
        additions
    }
}
