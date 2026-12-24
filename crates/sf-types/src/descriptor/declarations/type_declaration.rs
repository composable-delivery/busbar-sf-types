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
    Some(table[found.ok()?].1)
}

/// What the table states of one generated type.
#[derive(Debug, Clone, Copy)]
struct Stated {
    declared_by: DeclarationSource,
    fields: &'static [(&'static str, FieldDeclaration)],
    values: &'static [(&'static str, DeclarationSource)],
}

/// The declaring input of a type, of its fields and of its enum values. Only the
/// `declaration-sources` feature has these methods.
///
/// The generated table has a row for a type that the table's default input did not declare, or
/// that has a field or a value another input than its own declared or revised. A generated
/// type without a row was declared by the default input, with all of its fields and values.
///
/// | Descriptor | Found |
/// |---|---|
/// | of a generated type | its declaration |
/// | built with [`new`](Self::new) under the Salesforce name, the module and the Rust name of a generated type that is compiled in | that type's declaration |
/// | any other | `None` |
impl TypeDescriptor {
    /// What the table states of this type, or `None` when the catalog of this build has no
    /// type of this Salesforce name, module and Rust name.
    fn stated_declaration(&self) -> Option<Stated> {
        let key = (self.salesforce_name, self.module, self.rust_name);
        catalog()
            .types()
            .binary_search_by(|t| (t.salesforce_name, t.module, t.rust_name).cmp(&key))
            .ok()?;
        let key = (self.module, self.rust_name);
        let row = TYPES.binary_search_by(|row| (row.module, row.rust_name).cmp(&key));
        Some(match row {
            Ok(found) => {
                let row = &TYPES[found];
                Stated {
                    declared_by: row.declared_by,
                    fields: row.fields,
                    values: row.values,
                }
            }
            Err(_) => Stated {
                declared_by: DEFAULT,
                fields: &[],
                values: &[],
            },
        })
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
            .filter(|r| r.declared_by == DEFAULT && r.fields.is_empty() && r.values.is_empty())
            .map(|r| (r.module, r.rust_name))
            .collect();
        assert_eq!(restated, []);
        assert_eq!(DEFAULT.omission_basis(), None);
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
    #[cfg(feature = "full")]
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
