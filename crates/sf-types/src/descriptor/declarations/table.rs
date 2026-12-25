//! The macro that defines the statics of the generated `declaration_table` module.

/// Defines the statics of the generated `declaration_table` module: `INPUTS`, the inputs of
/// the generator; `DEFAULT`, the source of every generated type that has no row; and `TYPES`,
/// a row for each other type, sorted by module and Rust name as the lookup by binary search
/// needs. A table that states no `default` has a row for every type, and its `DEFAULT` is
/// `None`.
///
/// A source is the index of its input in `inputs`, alone or, for an entry of the omissions, in
/// parentheses with what the entry rests on: `(4 retrieve)`, `(4 evidence "https://…")` or
/// `(4 reference "https://…")`. An index past the inputs does not compile.
///
/// A row is the type's module, its Rust name and its source. A type with a field or a value to
/// state has two braces after them: its fields, then its values, each entry in parentheses
/// and sorted by name. A field is its wire name, its source and its revisions: nothing,
/// `numeric_kind` for the one revision that the source after `numeric_kind_by` gave the field
/// its numeric kind, or a bracketed list of a source and a [`Change`](super::Change) each.
///
/// Each list of a row is a `const` block, because a slice of values that a `const fn` returns
/// is not given the `'static` lifetime as an argument of a call.
macro_rules! declaration_statics {
    (
        inputs { $($kind:ident $name:literal $($version:literal)?,)* }
        $(default $default:tt)?
        $(numeric_kind_by $numeric:tt)?
        types {
            $($module:literal $rust_name:literal $by:tt
                $({ $($field:tt)* } { $($value:tt)* })?,)*
        }
    ) => {
        use $crate::descriptor::{DeclarationInput, DeclarationSource, TypeDeclaration};
        pub(crate) static INPUTS: &[DeclarationInput] = &[$(
            $crate::descriptor::declaration_statics!(@input $kind $name $($version)?)
        ),*];
        pub(crate) static DEFAULT: Option<DeclarationSource> =
            $crate::descriptor::declaration_statics!(@default $($default)?);
        $(
            static NUMERIC_KIND: &[$crate::descriptor::Revision] =
                &[$crate::descriptor::Revision::new(
                    $crate::descriptor::declaration_statics!(@source $numeric),
                    $crate::descriptor::Change::NumericKind,
                )];
        )?
        pub(crate) static TYPES: &[TypeDeclaration] = &[$(
            TypeDeclaration::new(
                $module,
                $rust_name,
                $crate::descriptor::declaration_statics!(@source $by),
                const { &[$($($crate::descriptor::declaration_statics!(@field $field)),*)?] },
                const { &[$($($crate::descriptor::declaration_statics!(@value $value)),*)?] },
            )
        ),*];
    };
    (@input package $name:literal $version:literal) => {
        DeclarationInput::new(
            $crate::descriptor::DeclarationInputKind::Package,
            $name,
            Some($version),
        )
    };
    (@input package $name:literal) => {
        DeclarationInput::new($crate::descriptor::DeclarationInputKind::Package, $name, None)
    };
    (@default) => {
        None
    };
    (@default $default:tt) => {
        Some($crate::descriptor::declaration_statics!(@source $default))
    };
    (@input declaration_directory $name:literal) => {
        DeclarationInput::new(
            $crate::descriptor::DeclarationInputKind::DeclarationDirectory,
            $name,
            None,
        )
    };
    (@input wsdl_additions $name:literal) => {
        DeclarationInput::new($crate::descriptor::DeclarationInputKind::WsdlAdditions, $name, None)
    };
    (@input text_kinds $name:literal) => {
        DeclarationInput::new($crate::descriptor::DeclarationInputKind::TextKinds, $name, None)
    };
    (@input omissions $name:literal) => {
        DeclarationInput::new($crate::descriptor::DeclarationInputKind::Omissions, $name, None)
    };
    (@input generator $name:literal) => {
        DeclarationInput::new($crate::descriptor::DeclarationInputKind::Generator, $name, None)
    };
    (@source $input:literal) => {
        DeclarationSource::new(&INPUTS[$input], None)
    };
    (@source ($input:literal retrieve)) => {
        DeclarationSource::new(
            &INPUTS[$input],
            Some($crate::descriptor::OmissionBasis::Retrieve),
        )
    };
    (@source ($input:literal evidence $url:literal)) => {
        DeclarationSource::new(
            &INPUTS[$input],
            Some($crate::descriptor::OmissionBasis::EvidenceUrl($url)),
        )
    };
    (@source ($input:literal reference $url:literal)) => {
        DeclarationSource::new(
            &INPUTS[$input],
            Some($crate::descriptor::OmissionBasis::ReferenceUrl($url)),
        )
    };
    (@field ($name:literal $by:tt)) => {
        (
            $name,
            $crate::descriptor::FieldDeclaration::new($crate::descriptor::declaration_statics!(@source $by), &[]),
        )
    };
    (@field ($name:literal $by:tt numeric_kind)) => {
        (
            $name,
            $crate::descriptor::FieldDeclaration::new(
                $crate::descriptor::declaration_statics!(@source $by),
                NUMERIC_KIND,
            ),
        )
    };
    (@field ($name:literal $by:tt [$($reviser:tt $change:ident),*])) => {
        (
            $name,
            $crate::descriptor::FieldDeclaration::new(
                $crate::descriptor::declaration_statics!(@source $by),
                const {
                    &[$($crate::descriptor::Revision::new(
                        $crate::descriptor::declaration_statics!(@source $reviser),
                        $crate::descriptor::Change::$change,
                    )),*]
                },
            ),
        )
    };
    (@value ($value:literal $by:tt)) => {
        ($value, $crate::descriptor::declaration_statics!(@source $by))
    };
}
pub(crate) use declaration_statics;
