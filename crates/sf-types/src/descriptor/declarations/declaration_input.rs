//! [`DeclarationInput`], [`DeclarationInputKind`] and [`declaration_inputs`].

use crate::declaration_table;
use serde::Serialize;

/// What an input of the generator is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum DeclarationInputKind {
    /// An npm package of TypeScript declarations.
    Package,
    /// A directory of TypeScript declarations in the generator's repository, which holds the
    /// declarations that no package has.
    DeclarationDirectory,
    /// The file of the types, elements and enum values that Metadata API WSDL files hold and
    /// the packages lack.
    WsdlAdditions,
    /// The file of what metadata documents hold and no other input declares.
    Omissions,
    /// The file of the string fields whose text a reference page states is the name of an
    /// object, the path of a field or a formula. It declares nothing and revises fields.
    TextKinds,
    /// The generator, which writes the type `ScratchOrgSettings` and makes a field that a
    /// package declares `any` an `XsiValue`.
    Generator,
}

/// One input of the generator that declares types, fields or enum values, or revises fields.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::{declaration_inputs, DeclarationInputKind};
///
/// let packages: Vec<&str> = declaration_inputs()
///     .iter()
///     .filter(|input| input.kind() == DeclarationInputKind::Package)
///     .map(|input| input.name())
///     .collect();
/// assert!(packages.contains(&"@salesforce/types"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DeclarationInput {
    kind: DeclarationInputKind,
    name: &'static str,
    version: Option<&'static str>,
}

impl DeclarationInput {
    /// The input `name` of `kind`, of the version `version`.
    pub(crate) const fn new(
        kind: DeclarationInputKind,
        name: &'static str,
        version: Option<&'static str>,
    ) -> Self {
        Self {
            kind,
            name,
            version,
        }
    }

    /// Returns what the input is.
    #[must_use]
    pub const fn kind(&self) -> DeclarationInputKind {
        self.kind
    }

    /// Returns the name of the input: the name of an npm package, such as
    /// `@salesforce/types`; the path of a directory or a file in the generator's repository,
    /// such as `sf-typegen/declarations` or `sf-typegen/schema/wsdl-additions.json`; or the
    /// generator's package name, `sf-typegen`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the version that the `package.json` of a package states.
    ///
    /// It is `None` for a package the table states no version for, and for every input that
    /// is not a [`Package`](DeclarationInputKind::Package).
    #[must_use]
    pub const fn version(&self) -> Option<&'static str> {
        self.version
    }
}

/// Returns every input of the generator that declares types, fields or enum values, or revises
/// fields, in the order the generator merges them: the packages and the directory of
/// declarations, the WSDL additions, the omissions, the text kinds, then the generator.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::declaration_inputs;
///
/// let types = declaration_inputs()
///     .iter()
///     .find(|input| input.name() == "@salesforce/types")
///     .expect("the generator reads @salesforce/types");
/// assert!(types.version().is_some());
/// ```
#[must_use]
pub fn declaration_inputs() -> &'static [DeclarationInput] {
    declaration_table::INPUTS
}
