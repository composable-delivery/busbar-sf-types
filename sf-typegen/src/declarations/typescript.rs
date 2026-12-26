//! The TypeScript a generation reads, parsed with `oxc_parser` into owned values.
//!
//! Only what the generator uses is kept: each file's imports, re-exports and its declarations
//! of interfaces, type aliases and namespaces, with every type expression as a [`TsType`]
//! that also carries the text it was written as.

use super::GenerationError;
use crate::schema_additions::NumericKind;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Declaration, ExportAllDeclaration, ExportNamedDeclaration, Expression, ImportDeclaration,
    ImportDeclarationSpecifier, ModuleExportName, PropertyKey, Statement,
    TSImportEqualsDeclaration, TSInterfaceDeclaration, TSLiteral, TSModuleDeclaration,
    TSModuleDeclarationBody, TSModuleDeclarationName, TSModuleReference, TSSignature, TSType,
    TSTypeAliasDeclaration, TSTypeName, TSTypeOperatorOperator,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use std::collections::BTreeMap;
use std::path::Path;

/// One parsed declaration file.
#[derive(Debug, Clone)]
pub(super) struct ParsedFile {
    /// Whether the file has a top-level `import` or `export`, which makes it a module rather
    /// than a global script.
    pub is_module: bool,
    /// The names its `import`s bind, by local name.
    pub imports: BTreeMap<String, Import>,
    /// Its `export … from` and `export *` statements, and its local `export { … }` lists.
    pub reexports: Vec<ReExport>,
    /// Its top-level declarations.
    pub scope: Scope,
}

/// The declarations of one scope: a file's top level or a namespace body.
#[derive(Debug, Clone, Default)]
pub(super) struct Scope {
    /// Each declared name, with its declaration.
    pub declarations: BTreeMap<String, Declared>,
}

/// A declaration and whether it is exported.
#[derive(Debug, Clone)]
pub(super) struct Declared {
    /// Whether the declaration carries `export` (members of a namespace always count as
    /// exported, as in an ambient namespace).
    pub exported: bool,
    /// What is declared.
    pub definition: Definition,
}

/// What a declaration declares.
#[derive(Debug, Clone)]
pub(super) enum Definition {
    /// `interface Name extends … { … }`.
    Interface {
        /// Whether it has type parameters.
        generic: bool,
        /// The `extends` clause, in order.
        extends: Vec<TsType>,
        /// The property members.
        members: Vec<Member>,
    },
    /// `type Name = …`.
    Alias {
        /// Whether it has type parameters.
        generic: bool,
        /// The aliased type.
        ty: TsType,
    },
    /// `namespace Name { … }`.
    Namespace(Scope),
    /// A class, enum, function or variable: a name that is not a type the generator reads.
    Other,
}

/// A property of an interface or object type.
#[derive(Debug, Clone)]
pub(super) struct Member {
    /// The property name.
    pub name: String,
    /// Whether it is written with `?`.
    pub optional: bool,
    /// Its type (`any` when unannotated).
    pub ty: TsType,
}

/// What an `import` binds a local name to.
#[derive(Debug, Clone)]
pub(super) enum Import {
    /// `import { imported as local } from 'specifier'` (or a default import, `default`).
    Named {
        /// The module specifier.
        specifier: String,
        /// The name the imported module exports.
        imported: String,
    },
    /// `import * as local from 'specifier'` or `import local = require('specifier')`.
    Namespace {
        /// The module specifier.
        specifier: String,
    },
    /// `import local = A.B`.
    Alias(Vec<String>),
}

/// A re-export statement.
#[derive(Debug, Clone)]
pub(super) enum ReExport {
    /// `export { local as exported } from 'specifier'`.
    Named {
        /// The module specifier.
        specifier: String,
        /// The name the other module exports.
        local: String,
        /// The name this module exports it as.
        exported: String,
    },
    /// `export * from 'specifier'`.
    Star {
        /// The module specifier.
        specifier: String,
    },
    /// `export { local as exported }`, naming a declaration or import of this file.
    Local {
        /// The name in this file.
        local: String,
        /// The exported name.
        exported: String,
    },
}

/// A TypeScript type expression and the text it was written as.
#[derive(Debug, Clone)]
pub(super) struct TsType {
    /// The expression.
    pub kind: TsKind,
    /// The source text of the expression.
    pub text: String,
}

/// The kinds of type expression the generator distinguishes.
#[derive(Debug, Clone)]
pub(super) enum TsKind {
    /// `string`.
    String,
    /// `number`.
    Number,
    /// A `number` that a schema addition gives a numeric kind.
    Numeric(NumericKind),
    /// `boolean`.
    Boolean,
    /// `any`.
    Any,
    /// `unknown`.
    Unknown,
    /// `object`.
    ObjectKeyword,
    /// `null`.
    Null,
    /// `undefined`.
    Undefined,
    /// A string literal type such as `'Active'`.
    StringLiteral(String),
    /// A reference to a named type, possibly qualified (`A.B`) and with type arguments.
    Reference {
        /// The name's segments.
        path: Vec<String>,
        /// The type arguments.
        args: Vec<TsType>,
    },
    /// `T[]`.
    Array(Box<TsType>),
    /// An element that a schema addition says repeats: a list of `T`, also when `T` is untyped,
    /// where `T[]` is one untyped value.
    Repeated(Box<TsType>),
    /// `A | B`.
    Union(Vec<TsType>),
    /// `A & B`.
    Intersection(Vec<TsType>),
    /// An object type `{ … }`: its properties and its string index signature, if any.
    Object {
        /// The property members.
        members: Vec<Member>,
        /// The value type of a `[key: string]: T` signature.
        index: Option<Box<TsType>>,
        /// Whether it has call, construct or method signatures.
        has_methods: bool,
    },
    /// A tuple type.
    Tuple,
    /// A function or constructor type.
    Function,
    /// Any other expression: a number literal, `keyof`, an indexed access, a conditional.
    Other,
}

/// Parses the declaration file at `path`.
pub(super) fn parse_file(path: &Path) -> Result<ParsedFile, GenerationError> {
    let source = std::fs::read_to_string(path).map_err(|source| GenerationError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::ts());
    let parsed = Parser::new(&allocator, &source, source_type).parse();
    if let Some(error) = parsed.diagnostics.errors().next() {
        return Err(GenerationError::Parse {
            file: path.to_path_buf(),
            message: error.to_string(),
        });
    }
    let reader = Reader { source: &source };
    let mut file = ParsedFile {
        is_module: false,
        imports: BTreeMap::new(),
        reexports: Vec::new(),
        scope: Scope::default(),
    };
    for statement in &parsed.program.body {
        reader.top_level(statement, &mut file);
    }
    Ok(file)
}

/// Reads oxc's AST into owned values, with the source to take texts from.
struct Reader<'s> {
    source: &'s str,
}

impl Reader<'_> {
    fn text(&self, span: Span) -> String {
        self.source
            .get(span.start as usize..span.end as usize)
            .unwrap_or_default()
            .to_owned()
    }

    fn top_level(&self, statement: &Statement<'_>, file: &mut ParsedFile) {
        match statement {
            Statement::ImportDeclaration(import) => {
                file.is_module = true;
                self.import(import, file);
            }
            Statement::TSImportEqualsDeclaration(import) => {
                if matches!(
                    import.module_reference,
                    TSModuleReference::ExternalModuleReference(_)
                ) {
                    file.is_module = true;
                }
                self.import_equals(import, file);
            }
            Statement::ExportNamedDeclaration(export) => {
                file.is_module = true;
                self.export_named(export, file);
            }
            Statement::ExportAllDeclaration(export) => {
                file.is_module = true;
                self.export_all(export, file);
            }
            Statement::ExportDefaultDeclaration(_) | Statement::TSExportAssignment(_) => {
                file.is_module = true;
            }
            _ => {
                if let Some(declaration) = statement.as_declaration() {
                    self.declaration(declaration, false, &mut file.scope);
                }
            }
        }
    }

    fn import(&self, import: &ImportDeclaration<'_>, file: &mut ParsedFile) {
        let specifier = import.source.value.to_string();
        for binding in import.specifiers.iter().flatten() {
            let (local, bound) = match binding {
                ImportDeclarationSpecifier::ImportSpecifier(named) => (
                    named.local.name.to_string(),
                    Import::Named {
                        specifier: specifier.clone(),
                        imported: export_name(&named.imported),
                    },
                ),
                ImportDeclarationSpecifier::ImportDefaultSpecifier(default) => (
                    default.local.name.to_string(),
                    Import::Named {
                        specifier: specifier.clone(),
                        imported: "default".to_owned(),
                    },
                ),
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(namespace) => (
                    namespace.local.name.to_string(),
                    Import::Namespace {
                        specifier: specifier.clone(),
                    },
                ),
            };
            file.imports.insert(local, bound);
        }
    }

    fn import_equals(&self, import: &TSImportEqualsDeclaration<'_>, file: &mut ParsedFile) {
        let bound = match &import.module_reference {
            TSModuleReference::ExternalModuleReference(external) => Import::Namespace {
                specifier: external.expression.value.to_string(),
            },
            TSModuleReference::IdentifierReference(name) => {
                Import::Alias(vec![name.name.to_string()])
            }
            TSModuleReference::QualifiedName(name) => {
                let mut path = Vec::new();
                type_name_path(&name.left, &mut path);
                path.push(name.right.name.to_string());
                Import::Alias(path)
            }
        };
        file.imports.insert(import.id.name.to_string(), bound);
    }

    fn export_named(&self, export: &ExportNamedDeclaration<'_>, file: &mut ParsedFile) {
        if let Some(declaration) = &export.declaration {
            self.declaration(declaration, true, &mut file.scope);
        }
        for specifier in &export.specifiers {
            let local = export_name(&specifier.local);
            let exported = export_name(&specifier.exported);
            file.reexports.push(match &export.source {
                Some(source) => ReExport::Named {
                    specifier: source.value.to_string(),
                    local,
                    exported,
                },
                None => ReExport::Local { local, exported },
            });
        }
    }

    fn export_all(&self, export: &ExportAllDeclaration<'_>, file: &mut ParsedFile) {
        if export.exported.is_none() {
            file.reexports.push(ReExport::Star {
                specifier: export.source.value.to_string(),
            });
        }
    }

    fn declaration(&self, declaration: &Declaration<'_>, exported: bool, scope: &mut Scope) {
        let (name, declared) = match declaration {
            Declaration::TSInterfaceDeclaration(interface) => {
                (interface.id.name.to_string(), self.interface(interface))
            }
            Declaration::TSTypeAliasDeclaration(alias) => {
                (alias.id.name.to_string(), self.alias(alias))
            }
            Declaration::TSModuleDeclaration(module) => match self.namespace(module) {
                Some(named) => named,
                None => return,
            },
            Declaration::ClassDeclaration(class) => match &class.id {
                Some(id) => (id.name.to_string(), Definition::Other),
                None => return,
            },
            Declaration::TSEnumDeclaration(declared) => {
                (declared.id.name.to_string(), Definition::Other)
            }
            Declaration::FunctionDeclaration(function) => match &function.id {
                Some(id) => (id.name.to_string(), Definition::Other),
                None => return,
            },
            Declaration::VariableDeclaration(_)
            | Declaration::TSGlobalDeclaration(_)
            | Declaration::TSImportEqualsDeclaration(_) => return,
        };
        insert(scope, name, exported, declared);
    }

    fn interface(&self, interface: &TSInterfaceDeclaration<'_>) -> Definition {
        let extends = interface
            .extends
            .iter()
            .map(|heritage| {
                let mut path = Vec::new();
                let named = expression_path(&heritage.expression, &mut path);
                let args = heritage
                    .type_arguments
                    .as_ref()
                    .map(|a| a.params.iter().map(|t| self.ty(t)).collect())
                    .unwrap_or_default();
                TsType {
                    kind: if named {
                        TsKind::Reference { path, args }
                    } else {
                        TsKind::Other
                    },
                    text: self.text(heritage.span),
                }
            })
            .collect();
        let (members, _, _) = self.signatures(&interface.body.body);
        Definition::Interface {
            generic: interface.type_parameters.is_some(),
            extends,
            members,
        }
    }

    fn alias(&self, alias: &TSTypeAliasDeclaration<'_>) -> Definition {
        Definition::Alias {
            generic: alias.type_parameters.is_some(),
            ty: self.ty(&alias.type_annotation),
        }
    }

    fn namespace(&self, module: &TSModuleDeclaration<'_>) -> Option<(String, Definition)> {
        let TSModuleDeclarationName::Identifier(id) = &module.id else {
            return None;
        };
        let mut scope = Scope::default();
        match &module.body {
            Some(TSModuleDeclarationBody::TSModuleBlock(block)) => {
                for statement in &block.body {
                    self.namespace_statement(statement, &mut scope);
                }
            }
            Some(TSModuleDeclarationBody::TSModuleDeclaration(nested)) => {
                if let Some((name, declared)) = self.namespace(nested) {
                    insert(&mut scope, name, true, declared);
                }
            }
            None => {}
        }
        Some((id.name.to_string(), Definition::Namespace(scope)))
    }

    fn namespace_statement(&self, statement: &Statement<'_>, scope: &mut Scope) {
        if let Statement::ExportNamedDeclaration(export) = statement {
            if let Some(declaration) = &export.declaration {
                self.declaration(declaration, true, scope);
            }
        } else if let Some(declaration) = statement.as_declaration() {
            self.declaration(declaration, true, scope);
        }
    }

    /// The property members of a list of signatures, the value type of its string index
    /// signature, and whether it has call, construct or method signatures.
    fn signatures(&self, signatures: &[TSSignature<'_>]) -> (Vec<Member>, Option<TsType>, bool) {
        let mut members = Vec::new();
        let mut index = None;
        let mut has_methods = false;
        for signature in signatures {
            match signature {
                TSSignature::TSPropertySignature(property) => {
                    let Some(name) = property_name(&property.key) else {
                        continue;
                    };
                    let ty = property.type_annotation.as_ref().map_or_else(
                        || TsType {
                            kind: TsKind::Any,
                            text: "any".to_owned(),
                        },
                        |annotation| self.ty(&annotation.type_annotation),
                    );
                    members.push(Member {
                        name,
                        optional: property.optional,
                        ty,
                    });
                }
                TSSignature::TSIndexSignature(signature) => {
                    let keyed_by_string = signature.parameters.iter().all(|p| {
                        matches!(
                            p.type_annotation.type_annotation,
                            TSType::TSStringKeyword(_)
                        )
                    });
                    if keyed_by_string {
                        index = Some(self.ty(&signature.type_annotation.type_annotation));
                    }
                }
                TSSignature::TSCallSignatureDeclaration(_)
                | TSSignature::TSConstructSignatureDeclaration(_)
                | TSSignature::TSMethodSignature(_) => has_methods = true,
            }
        }
        (members, index, has_methods)
    }

    fn ty(&self, ty: &TSType<'_>) -> TsType {
        let kind = match ty {
            TSType::TSStringKeyword(_) => TsKind::String,
            TSType::TSNumberKeyword(_) => TsKind::Number,
            TSType::TSBooleanKeyword(_) => TsKind::Boolean,
            TSType::TSAnyKeyword(_) => TsKind::Any,
            TSType::TSUnknownKeyword(_) => TsKind::Unknown,
            TSType::TSObjectKeyword(_) => TsKind::ObjectKeyword,
            TSType::TSNullKeyword(_) => TsKind::Null,
            TSType::TSUndefinedKeyword(_) => TsKind::Undefined,
            TSType::TSLiteralType(literal) => match &literal.literal {
                TSLiteral::StringLiteral(value) => TsKind::StringLiteral(value.value.to_string()),
                _ => TsKind::Other,
            },
            TSType::TSTypeReference(reference) => {
                let mut path = Vec::new();
                if type_name_path(&reference.type_name, &mut path) {
                    TsKind::Reference {
                        path,
                        args: reference
                            .type_arguments
                            .as_ref()
                            .map(|a| a.params.iter().map(|t| self.ty(t)).collect())
                            .unwrap_or_default(),
                    }
                } else {
                    TsKind::Other
                }
            }
            TSType::TSArrayType(array) => TsKind::Array(Box::new(self.ty(&array.element_type))),
            TSType::TSUnionType(union) => {
                TsKind::Union(union.types.iter().map(|t| self.ty(t)).collect())
            }
            TSType::TSIntersectionType(intersection) => {
                TsKind::Intersection(intersection.types.iter().map(|t| self.ty(t)).collect())
            }
            TSType::TSTypeLiteral(literal) => {
                let (members, index, has_methods) = self.signatures(&literal.members);
                TsKind::Object {
                    members,
                    index: index.map(Box::new),
                    has_methods,
                }
            }
            TSType::TSParenthesizedType(inner) => return self.ty(&inner.type_annotation),
            TSType::TSTypeOperatorType(operator)
                if operator.operator == TSTypeOperatorOperator::Readonly =>
            {
                return self.ty(&operator.type_annotation);
            }
            TSType::TSTupleType(_) => TsKind::Tuple,
            TSType::TSFunctionType(_) | TSType::TSConstructorType(_) => TsKind::Function,
            _ => TsKind::Other,
        };
        TsType {
            kind,
            text: self.text(ty.span()),
        }
    }
}

/// Adds a declaration to a scope. A second declaration of a name keeps the first type
/// declaration, merges a second interface's members into the first (TypeScript's declaration
/// merging), and lets a type declaration replace a non-type one.
fn insert(scope: &mut Scope, name: String, exported: bool, definition: Definition) {
    match scope.declarations.get_mut(&name) {
        None => {
            scope.declarations.insert(
                name,
                Declared {
                    exported,
                    definition,
                },
            );
        }
        Some(existing) => {
            existing.exported |= exported;
            match (&mut existing.definition, definition) {
                (
                    Definition::Interface {
                        extends, members, ..
                    },
                    Definition::Interface {
                        extends: more_extends,
                        members: more_members,
                        ..
                    },
                ) => {
                    extends.extend(more_extends);
                    members.extend(more_members);
                }
                (Definition::Namespace(scope), Definition::Namespace(more)) => {
                    for (name, declared) in more.declarations {
                        insert(scope, name, declared.exported, declared.definition);
                    }
                }
                (slot @ Definition::Other, replacement) => *slot = replacement,
                _ => {}
            }
        }
    }
}

fn export_name(name: &ModuleExportName<'_>) -> String {
    match name {
        ModuleExportName::IdentifierName(n) => n.name.to_string(),
        ModuleExportName::IdentifierReference(n) => n.name.to_string(),
        ModuleExportName::StringLiteral(n) => n.value.to_string(),
    }
}

fn property_name(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
        PropertyKey::Identifier(id) => Some(id.name.to_string()),
        PropertyKey::StringLiteral(s) => Some(s.value.to_string()),
        _ => None,
    }
}

/// Appends the segments of a type name to `path`; `false` for `this`.
fn type_name_path(name: &TSTypeName<'_>, path: &mut Vec<String>) -> bool {
    match name {
        TSTypeName::IdentifierReference(id) => {
            path.push(id.name.to_string());
            true
        }
        TSTypeName::QualifiedName(qualified) => {
            let named = type_name_path(&qualified.left, path);
            path.push(qualified.right.name.to_string());
            named
        }
        TSTypeName::ThisExpression(_) => false,
    }
}

/// Appends the segments of an `extends` expression (`A` or `A.B`) to `path`; `false` for
/// anything else.
fn expression_path(expression: &Expression<'_>, path: &mut Vec<String>) -> bool {
    match expression {
        Expression::Identifier(id) => {
            path.push(id.name.to_string());
            true
        }
        Expression::StaticMemberExpression(member) => {
            let named = expression_path(&member.object, path);
            path.push(member.property.name.to_string());
            named
        }
        _ => false,
    }
}
