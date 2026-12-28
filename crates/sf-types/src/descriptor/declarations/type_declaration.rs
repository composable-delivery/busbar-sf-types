//! The declaration a [`TypeDescriptor`] states, found in the generated table.

use super::{DeclarationSource, FieldDeclaration};
use crate::declaration_table::{DEFAULT, TYPES};
use crate::descriptor::{catalog, TypeDescriptor};

/// The row of one generated type in the declaration table: its own source, and each field and
/// enum value whose declaration is not the type's.
#[derive(Debug)]
pub(crate) struct TypeDeclaration {
    module: &'static str,
    rust_name: &'static str,
    declared_by: DeclarationSource,
    fields: &'static [(&'static str, FieldDeclaration)],
    values: &'static [(&'static str, DeclarationSource)],
}

impl TypeDeclaration {
    /// The row of the type `rust_name` of `module`, declared by `declared_by`, with `fields`
    /// by wire name and `values` by text, each in ascending order.
    pub(crate) const fn new(
        module: &'static str,
        rust_name: &'static str,
        declared_by: DeclarationSource,
        fields: &'static [(&'static str, FieldDeclaration)],
        values: &'static [(&'static str, DeclarationSource)],
    ) -> Self {
        Self {
            module,
            rust_name,
            declared_by,
            fields,
            values,
        }
    }
}

/// Returns the value of the entry of `table`, sorted by name, that is named `name`.
fn find<T: Copy>(table: &[(&'static str, T)], name: &str) -> Option<T> {
    let found = table.binary_search_by(|(entry, _)| (*entry).cmp(name));
    let (_, value) = table.get(found.ok()?)?;
    Some(*value)
}

/// What the table states of one generated type.
#[derive(Debug, Clone, Copy)]
struct Stated {
    declared_by: DeclarationSource,
    fields: &'static [(&'static str, FieldDeclaration)],
    values: &'static [(&'static str, DeclarationSource)],
}

impl Stated {
    /// What a table of the rows `types`, sorted by module and Rust name, and of the default
    /// source `default` states of the generated type `rust_name` of `module`: its row, or
    /// without one that `default` declared it with all of its fields and values. `None` when
    /// the type has no row and the table states no default.
    fn of(
        types: &'static [TypeDeclaration],
        default: Option<DeclarationSource>,
        module: &str,
        rust_name: &str,
    ) -> Option<Self> {
        let key = (module, rust_name);
        let row = types
            .binary_search_by(|row| (row.module, row.rust_name).cmp(&key))
            .ok()
            .and_then(|found| types.get(found));
        match row {
            Some(row) => Some(Self {
                declared_by: row.declared_by,
                fields: row.fields,
                values: row.values,
            }),
            None => Some(Self {
                declared_by: default?,
                fields: &[],
                values: &[],
            }),
        }
    }
}

/// The declaring input of a type, of its fields and of its enum values. Only the
/// `declaration-sources` feature has these methods.
///
/// A descriptor has a declaration when it is the descriptor of a generated type that is
/// compiled in: equal to it in every part. A descriptor built with [`new`](Self::new) under
/// the names of a generated type is not that type's descriptor unless it states the same kind,
/// fields and everything else, and otherwise has no declaration.
impl TypeDescriptor {
    /// What the table states of this type, or `None` when this is not the descriptor of a
    /// type of the catalog of this build.
    fn stated_declaration(&self) -> Option<Stated> {
        let types = catalog().types();
        let key = (self.salesforce_name, self.module, self.rust_name);
        let found = types
            .binary_search_by(|t| (t.salesforce_name, t.module, t.rust_name).cmp(&key))
            .ok()?;
        if types.get(found).copied() != Some(self) {
            return None;
        }
        Stated::of(TYPES, DEFAULT, self.module, self.rust_name)
    }

    /// Returns the input that declared this type, or `None` for a descriptor of no type that
    /// this crate generates.
    ///
    /// A struct that the generator writes for an inline object type is declared by the input
    /// of the type that holds it.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::{TypeDescriptor, TypeKind};
    ///
    /// static WIDGET: TypeDescriptor = TypeDescriptor::new(
    ///     "Widget",
    ///     Some("Widget"),
    ///     TypeKind::MetadataComponent,
    ///     "example",
    ///     "example",
    /// );
    /// assert_eq!(WIDGET.declared_by(), None);
    /// ```
    #[must_use]
    pub fn declared_by(&self) -> Option<DeclarationSource> {
        Some(self.stated_declaration()?.declared_by)
    }

    /// Returns the input that declared the field whose wire name is `wire_name`, and the
    /// revisions of it.
    ///
    /// It is `None` when the type has no field of that wire name, and for a descriptor of no
    /// type that this crate generates. The wire name of an XML attribute begins with `@`, as
    /// [`FieldDescriptor::wire_name`](crate::descriptor::FieldDescriptor::wire_name) gives it.
    #[must_use]
    pub fn field_declaration(&self, wire_name: &str) -> Option<FieldDeclaration> {
        self.field(wire_name)?;
        let stated = self.stated_declaration()?;
        Some(
            find(stated.fields, wire_name)
                .unwrap_or(FieldDeclaration::new(stated.declared_by, &[])),
        )
    }

    /// Returns the input that declared the enum value whose text is `value`.
    ///
    /// It is `None` when `value` is not one of the
    /// [`declared_values`](Self::declared_values), and for a descriptor of no type that this
    /// crate generates.
    #[must_use]
    pub fn value_declared_by(&self, value: &str) -> Option<DeclarationSource> {
        if !self.declared_values.contains(&value) {
            return None;
        }
        let stated = self.stated_declaration()?;
        Some(find(stated.values, value).unwrap_or(stated.declared_by))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::descriptor::DeclarationInputKind;

    /// The compiled-in descriptor of the type of `row`.
    fn descriptor(row: &TypeDeclaration) -> Option<&'static TypeDescriptor> {
        catalog()
            .types()
            .iter()
            .copied()
            .find(|t| t.module == row.module && t.rust_name == row.rust_name)
    }

    #[test]
    fn the_rows_and_their_fields_and_values_are_strictly_ascending() {
        let keys: Vec<(&str, &str)> = TYPES.iter().map(|r| (r.module, r.rust_name)).collect();
        assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
        for row in TYPES {
            let fields: Vec<&str> = row.fields.iter().map(|(name, _)| *name).collect();
            assert!(
                fields.windows(2).all(|pair| pair[0] < pair[1]),
                "{}::{}: {fields:?}",
                row.module,
                row.rust_name
            );
            let values: Vec<&str> = row.values.iter().map(|(value, _)| *value).collect();
            assert!(
                values.windows(2).all(|pair| pair[0] < pair[1]),
                "{}::{}: {values:?}",
                row.module,
                row.rust_name
            );
        }
    }

    #[test]
    fn no_row_restates_the_default() {
        let restated: Vec<(&str, &str)> = TYPES
            .iter()
            .filter(|r| {
                Some(r.declared_by) == DEFAULT && r.fields.is_empty() && r.values.is_empty()
            })
            .map(|r| (r.module, r.rust_name))
            .collect();
        assert_eq!(restated, []);
        assert_eq!(DEFAULT.and_then(|source| source.omission_basis()), None);
    }

    /// A table of one input that states no default, and a row for its one type.
    mod without_default {
        crate::descriptor::declaration_statics! {
            inputs {
                declaration_directory "tools/declarations",
            }
            types {
                "example" "Widget" 0,
            }
        }
    }

    #[test]
    fn a_table_that_states_no_default_has_none() {
        assert_eq!(without_default::DEFAULT, None);
        let [input] = without_default::INPUTS else {
            panic!("the table has one input");
        };
        assert_eq!(input.kind(), DeclarationInputKind::DeclarationDirectory);
        assert_eq!(input.name(), "tools/declarations");
        assert_eq!(input.version(), None);
        let [row] = without_default::TYPES else {
            panic!("the table has one row");
        };
        assert_eq!(row.declared_by.input(), input);
    }

    #[test]
    fn without_a_default_a_type_has_a_declaration_only_when_it_has_a_row() {
        let lookup = |module: &str, rust_name: &str| {
            Stated::of(
                without_default::TYPES,
                without_default::DEFAULT,
                module,
                rust_name,
            )
        };
        let [input] = without_default::INPUTS else {
            panic!("the table has one input");
        };
        let widget = lookup("example", "Widget").expect("the type has a row");
        assert!(std::ptr::eq(widget.declared_by.input(), input));
        assert!(widget.fields.is_empty());
        assert!(widget.values.is_empty());
        // No row, and no default to have declared them.
        for (module, rust_name) in [
            ("example", "Gadget"),
            ("other", "Widget"),
            ("example", "widget"),
            ("", ""),
        ] {
            assert!(lookup(module, rust_name).is_none(), "{module}::{rust_name}");
        }
    }

    /// A table of two inputs whose default is the first, and a row for the one type the
    /// second declared.
    mod with_default {
        crate::descriptor::declaration_statics! {
            inputs {
                package "@zz/widgets" "1.2.3", declaration_directory "tools/declarations",
            }
            default 0
            types {
                "example" "Widget" 1,
            }
        }
    }

    #[test]
    fn with_a_default_a_type_without_a_row_is_declared_by_the_default() {
        let lookup = |module: &str, rust_name: &str| {
            Stated::of(
                with_default::TYPES,
                with_default::DEFAULT,
                module,
                rust_name,
            )
        };
        let [package, directory] = with_default::INPUTS else {
            panic!("the table has two inputs");
        };
        let widget = lookup("example", "Widget").expect("the type has a row");
        assert!(std::ptr::eq(widget.declared_by.input(), directory));
        let gadget = lookup("example", "Gadget").expect("the default declared it");
        assert!(std::ptr::eq(gadget.declared_by.input(), package));
        assert_eq!(Some(gadget.declared_by), with_default::DEFAULT);
        assert!(gadget.fields.is_empty());
        assert!(gadget.values.is_empty());
    }

    #[test]
    fn a_descriptor_that_only_shares_the_names_of_a_generated_type_has_no_declaration() {
        // Every type of the catalog is gated on a feature, so a build with no category
        // feature has none to share names with.
        let mut with_a_field = 0_usize;
        for generated in catalog().types().iter().copied() {
            let name = generated.rust_name;
            assert!(generated.declared_by().is_some(), "{name}");
            // The same Salesforce name, kind, module and Rust name, behind another feature.
            let elsewhere = TypeDescriptor::new(
                generated.rust_name,
                generated.salesforce_name,
                generated.kind,
                generated.module,
                "a-feature-of-no-generated-type",
            );
            assert_ne!(elsewhere, *generated, "{name}");
            assert_eq!(elsewhere.declared_by(), None, "{name}");
            // A copy that is equal in every part is the type's descriptor.
            let copy = *generated;
            assert_eq!(copy.declared_by(), generated.declared_by(), "{name}");
            let Some(field) = generated.fields.first() else {
                continue;
            };
            with_a_field += 1;
            // The same names, kind and feature, and no field.
            let fieldless = TypeDescriptor::new(
                generated.rust_name,
                generated.salesforce_name,
                generated.kind,
                generated.module,
                generated.feature,
            );
            assert_ne!(fieldless, *generated, "{name}");
            assert_eq!(fieldless.declared_by(), None, "{name}");
            assert!(
                generated.field_declaration(field.wire_name()).is_some(),
                "{name}"
            );
            assert_eq!(
                fieldless.field_declaration(field.wire_name()),
                None,
                "{name}"
            );
        }
        // Whenever a type is compiled in, one with a field is: no feature compiles enums alone.
        assert_eq!(with_a_field > 0, !catalog().types().is_empty());
    }

    #[test]
    fn every_key_of_a_compiled_in_row_names_a_field_or_a_declared_value_of_its_type() {
        let mut misplaced = Vec::new();
        for row in TYPES {
            let Some(descriptor) = descriptor(row) else {
                continue;
            };
            for (name, declaration) in row.fields {
                if descriptor.field(name).is_none() {
                    misplaced.push(format!("{}::{}.{name}", row.module, row.rust_name));
                }
                // Each row is read back through the lookup, so a key it cannot find fails.
                assert_eq!(descriptor.field_declaration(name), Some(*declaration));
            }
            for (value, source) in row.values {
                if !descriptor.declared_values.contains(value) {
                    misplaced.push(format!("{}::{}: {value}", row.module, row.rust_name));
                }
                assert_eq!(descriptor.value_declared_by(value), Some(*source));
            }
        }
        assert_eq!(misplaced, Vec::<String>::new());
    }

    #[test]
    fn a_row_states_a_field_only_where_it_is_not_as_its_type_declares_it() {
        for row in TYPES {
            for (name, declaration) in row.fields {
                assert!(
                    declaration.declared_by() != row.declared_by
                        || !declaration.revised_by().is_empty(),
                    "{}::{}.{name}",
                    row.module,
                    row.rust_name
                );
            }
            for (value, source) in row.values {
                assert_ne!(
                    *source, row.declared_by,
                    "{}::{}: {value}",
                    row.module, row.rust_name
                );
            }
        }
    }

    #[test]
    fn only_an_entry_of_the_omissions_states_what_it_rests_on() {
        let sources = TYPES.iter().flat_map(|row| {
            let fields = row.fields.iter().flat_map(|(_, field)| {
                std::iter::once(field.declared_by())
                    .chain(field.revised_by().iter().map(|revision| revision.by()))
            });
            std::iter::once(row.declared_by)
                .chain(fields)
                .chain(row.values.iter().map(|(_, source)| *source))
        });
        for source in sources {
            assert_eq!(
                source.input().kind() == DeclarationInputKind::Omissions,
                source.omission_basis().is_some(),
                "{source:?}"
            );
        }
    }

    /// With every type compiled in, each row is a type of the catalog, so no row is one the
    /// lookup never reaches.
    #[cfg(feature = "all-types")]
    #[test]
    fn every_row_is_a_type_of_the_catalog() {
        let absent: Vec<(&str, &str)> = TYPES
            .iter()
            .filter(|row| descriptor(row).is_none())
            .map(|row| (row.module, row.rust_name))
            .collect();
        assert_eq!(absent, []);
    }
}
