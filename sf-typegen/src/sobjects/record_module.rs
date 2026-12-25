//! The text of one object's record module, in the form of the exemplar
//! `busbar_sf_types::sobjects::permission_set_assignment`.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use convert_case::{Case, Casing};

use super::changes::{is_secret, new_field_role};
use super::declared_record::DeclaredRecord;
use super::{
    DescribeField, DescribeFieldType, DescribeSObject, Equality, NewFieldRole, RustType,
    SObjectApi, SObjectTarget, ValueType, ValueTypeScope, ORG_VALUED_PICKLISTS, VALUE_TYPE_FIELDS,
};
use crate::declarations::naming;

/// Which generated struct a field's type is written for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    /// The record and its `<Object>WithoutSecrets`, read from the server.
    Record,
    /// `New<Object>`, sent on create.
    New,
}

/// Another object of the same generation, as a reference or a child relationship names it.
#[derive(Debug, Clone)]
pub(super) struct Peer {
    /// The object's API name, such as `User`.
    pub(super) api_name: String,
    /// The module's name, such as `user`.
    pub(super) module: String,
    /// The record type's name, such as `User`.
    pub(super) rust_name: String,
    /// The feature, such as `sobject-user`.
    pub(super) feature: String,
    /// The field enum's variant of each field, by API name.
    pub(super) variants: std::collections::BTreeMap<String, String>,
}

/// The most fields a record has while `Deserialize` is derived for it. serde's derived
/// implementation nests one scope for each field, and `rustc` overflows its stack writing the
/// debug information of a thousand, so a larger record gets an implementation of
/// `struct_reader::ReadFields`.
const DERIVED_FIELDS_LIMIT: usize = 256;

/// One field of a struct whose `Deserialize` is written here.
struct ReadField<'f> {
    ident: &'f str,
    wire: &'f str,
    required: bool,
}

/// The `impl Deserialize` and `impl ReadFields` of the struct `name`, whose value before any
/// entry is read is `unset`.
fn write_deserialize(
    out: &mut String,
    reader: &str,
    name: &str,
    unset: &str,
    fields: &[ReadField<'_>],
) {
    let _ = writeln!(
        out,
        "impl<'de> serde::Deserialize<'de> for {name} {{\n    fn deserialize<D: \
         serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{\n        \
         {reader}::deserialize_fields(deserializer)\n    }}\n}}\n"
    );
    let _ = writeln!(
        out,
        "impl<'de> {reader}::ReadFields<'de> for {name} {{\n    const NAME: \
         &'static str = \"{name}\";\n    const FIELDS: &'static [&'static str] = &["
    );
    for field in fields {
        let _ = writeln!(out, "        \"{}\",", field.wire);
    }
    let required: Vec<String> = fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.required)
        .map(|(index, _)| index.to_string())
        .collect();
    let _ = writeln!(
        out,
        "    ];\n    const REQUIRED: &'static [usize] = &[{}];\n",
        required.join(", ")
    );
    let _ = writeln!(out, "    fn unset() -> Self {{\n        {unset}\n    }}\n");
    out.push_str(
        "    fn read_field<A: serde::de::MapAccess<'de>>(\n        &mut self,\n        index: \
         usize,\n        map: &mut A,\n    ) -> Result<(), A::Error> {\n        match index {\n",
    );
    for (index, field) in fields.iter().enumerate() {
        let _ = writeln!(
            out,
            "            {index} => self.{} = map.next_value()?,",
            field.ident
        );
    }
    out.push_str("            _ => {}\n        }\n        Ok(())\n    }\n}\n\n");
}

/// The widest a generated doc comment line is, indentation included.
const DOC_WIDTH: usize = 100;

/// The optional dependencies a record module can need, by the Rust type that needs them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum OptionalDependency {
    /// `jiff`, for a `date` field, which is a `jiff::civil::Date`.
    Jiff,
    /// `rust_decimal`, for a `currency` field.
    RustDecimal,
    /// `secrecy`, for a secret field.
    Secrecy,
    /// `serde_with`, for a `multipicklist` field.
    SerdeWith,
}

impl OptionalDependency {
    /// The dependency's crate name.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Jiff => "jiff",
            Self::RustDecimal => "rust_decimal",
            Self::Secrecy => "secrecy",
            Self::SerdeWith => "serde_with",
        }
    }

    /// The manifest entry the generator adds when the dependency is missing: its version and
    /// features.
    pub(super) fn requirement(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Self::Jiff => ("1.0.1", &["serde"]),
            Self::RustDecimal => ("1.43.0", &[]),
            Self::Secrecy => ("0.10.3", &["serde"]),
            Self::SerdeWith => ("3.24.0", &[]),
        }
    }
}

/// One object, planned: its names and each field's.
#[derive(Debug, Clone)]
pub(super) struct ObjectPlan<'a> {
    pub(super) api: SObjectApi,
    pub(super) describe: &'a DescribeSObject,
    pub(super) target: SObjectTarget,
    pub(super) api_version: &'a str,
    /// The module's name, such as `permission_set_assignment`.
    pub(super) module: String,
    /// The feature, such as `sobject-permission-set-assignment`.
    pub(super) feature: String,
    /// The record type's name, such as `PermissionSetAssignment`.
    pub(super) rust_name: String,
    pub(super) fields: Vec<FieldPlan<'a>>,
    /// The object's declared type, for an object of `ListedSObject::declared_type`.
    pub(super) declared: Option<&'a DeclaredRecord>,
    /// Whether items are named by full `crate::` paths, as in the declared type's module.
    absolute: bool,
    /// Every object of the generation, this one included.
    pub(super) peers: Vec<Peer>,
}

/// One field, planned.
#[derive(Debug, Clone)]
pub(super) struct FieldPlan<'a> {
    pub(super) field: &'a DescribeField,
    /// The struct field's identifier, such as `r#type`.
    pub(super) ident: String,
    /// The struct field's name without `r#`, as the descriptor states it.
    pub(super) rust_name: String,
    /// The field enum's variant.
    pub(super) variant: String,
    pub(super) secret: bool,
    pub(super) role: NewFieldRole,
    /// The value enum of a restricted picklist: its name and `(variant, value)`s.
    pub(super) value_enum: Option<(String, Vec<(String, String)>)>,
    /// The type the declaration decides, inside the `Option`, by a `crate::` path.
    pub(super) declared_type: Option<String>,
    /// The checked value type of a [`VALUE_TYPE_FIELDS`] entry, and where it applies.
    pub(super) value_type: Option<(ValueType, ValueTypeScope)>,
}

impl<'a> ObjectPlan<'a> {
    pub(super) fn new(
        api: SObjectApi,
        describe: &'a DescribeSObject,
        target: SObjectTarget,
        api_version: &'a str,
        declared: Option<&'a DeclaredRecord>,
    ) -> Self {
        let rust_name = naming::type_ident_name(&describe.name);
        let module = naming::field_ident_name(&naming::snake_case(&describe.name));
        let feature = format!("sobject-{}", describe.name.to_case(Case::Kebab));
        let mut idents = BTreeSet::new();
        let mut variants = BTreeSet::new();
        let fields = describe
            .fields
            .iter()
            .map(|field| {
                let rust_name = unique(&mut idents, naming::snake_case(&field.name), "_");
                let ident = naming::field_ident_name(&rust_name);
                let variant = unique(&mut variants, naming::type_ident_name(&field.name), "");
                let org_valued = ORG_VALUED_PICKLISTS.iter().any(|picklist| {
                    picklist.object == describe.name && picklist.field == field.name
                });
                let declared_type =
                    declared.and_then(|declared| declared.field_types.get(&field.name).cloned());
                let enumerated = matches!(
                    field.field_type,
                    DescribeFieldType::Picklist | DescribeFieldType::MultiPicklist
                ) && field.restricted_picklist
                    && !org_valued
                    && !field.picklist_values.is_empty()
                    && declared_type.is_none();
                let value_type = VALUE_TYPE_FIELDS
                    .iter()
                    .find(|entry| entry.object == describe.name && entry.field == field.name)
                    .map(|entry| (entry.value_type, entry.scope));
                let value_enum = enumerated.then(|| {
                    let mut taken = BTreeSet::new();
                    let values = field
                        .picklist_values
                        .iter()
                        .map(|value| {
                            let name = naming::variant_ident_name(&value.value);
                            (unique(&mut taken, name, ""), value.value.clone())
                        })
                        .collect();
                    let object = naming::type_ident_name(&describe.name);
                    (format!("{object}{variant}Value"), values)
                });
                FieldPlan {
                    field,
                    ident,
                    rust_name,
                    variant,
                    secret: is_secret(&describe.name, field),
                    role: new_field_role(&describe.name, field),
                    value_enum,
                    declared_type,
                    value_type,
                }
            })
            .collect();
        Self {
            api,
            describe,
            target,
            api_version,
            module,
            feature,
            rust_name,
            fields,
            declared,
            absolute: false,
            peers: Vec::new(),
        }
    }

    /// This object as another object of its generation names it.
    pub(super) fn peer(&self) -> Peer {
        Peer {
            api_name: self.describe.name.clone(),
            module: self.module.clone(),
            rust_name: self.rust_name.clone(),
            feature: self.feature.clone(),
            variants: self
                .fields
                .iter()
                .map(|field| (field.field.name.clone(), field.variant.clone()))
                .collect(),
        }
    }

    /// The object of the generation named `api_name`.
    fn peer_named(&self, api_name: &str) -> Option<&Peer> {
        self.peers.iter().find(|peer| peer.api_name == api_name)
    }

    /// The typed references: for each reference field with a relationship name and exactly
    /// one target that is an object of the generation, the type's name, the field and the
    /// target.
    fn references(&self) -> Vec<(String, &FieldPlan<'a>, &Peer)> {
        let mut taken = BTreeSet::new();
        let mut found = Vec::new();
        for field in &self.fields {
            let (Some(relationship), [target]) = (
                &field.field.relationship_name,
                field.field.reference_to.as_slice(),
            ) else {
                continue;
            };
            let Some(peer) = self.peer_named(target) else {
                continue;
            };
            if taken.insert(relationship.clone()) {
                found.push((relationship.clone(), field, peer));
            }
        }
        found
    }

    /// The typed child relationships: for each named child relationship whose child is an
    /// object of the generation, its name, the child and the child's field variant.
    fn children(&self) -> Vec<(&'a str, &Peer, String)> {
        self.child_relationships()
            .filter_map(|(name, child)| {
                let peer = self.peer_named(&child.child_sobject)?;
                let variant = peer.variants.get(&child.field)?.clone();
                Some((name, peer, variant))
            })
            .collect()
    }

    /// The weakest comparison of `fields` on `side`, the declared members included.
    fn equality(&self, fields: &[&FieldPlan<'_>], side: Side) -> Equality {
        let extra = self
            .declared
            .iter()
            .filter(|_| side == Side::Record)
            .flat_map(|declared| &declared.extra_members)
            .map(|member| member.equality);
        fields
            .iter()
            .map(|field| self.field_equality(field))
            .chain(extra)
            .min()
            .unwrap_or(Equality::EqAndHash)
    }

    /// The comparison traits of `field`'s type.
    fn field_equality(&self, field: &FieldPlan<'_>) -> Equality {
        if field.secret {
            return Equality::None;
        }
        if field.declared_type.is_some() {
            return self
                .declared
                .and_then(|declared| declared.field_equalities.get(&field.field.name))
                .copied()
                .unwrap_or(Equality::PartialEqOnly);
        }
        if field.value_type.is_some() || field.value_enum.is_some() {
            return Equality::EqAndHash;
        }
        field.field.field_type.rust_type().equality()
    }

    /// The comparison derives of `equality`, each followed by `, `.
    fn equality_derives(equality: Equality) -> &'static str {
        match equality {
            Equality::None => "",
            Equality::PartialEqOnly => "PartialEq, ",
            Equality::EqOnly => "PartialEq, Eq, ",
            Equality::EqAndHash => "PartialEq, Eq, Hash, ",
        }
    }

    /// The `busbar-sf-types` features the module's checked value types need.
    pub(super) fn value_features(&self) -> BTreeSet<&'static str> {
        self.fields
            .iter()
            .filter(|field| !field.secret)
            .filter_map(|field| field.value_type)
            .filter_map(|(value_type, _)| value_type.feature())
            .collect()
    }

    /// The module's path inside its crate, such as `sobjects::permission_set_assignment`.
    pub(super) fn module_path(&self) -> String {
        format!("sobjects::{}", self.module)
    }

    /// The name of the descriptor static, such as
    /// `PERMISSION_SET_ASSIGNMENT_SOBJECT_DESCRIPTOR`.
    pub(super) fn descriptor_name(&self) -> String {
        format!(
            "{}_SOBJECT_DESCRIPTOR",
            naming::screaming_snake_case(&self.describe.name)
        )
    }

    /// The name of every item the record module defines, and of every item the declared
    /// module receives, in the order they are written; two equal names are a collision.
    pub(super) fn item_names(&self) -> (Vec<String>, Vec<String>) {
        let record = &self.rust_name;
        let mut own = Vec::new();
        let mut declared = Vec::new();
        let structs = if self.declared.is_some() {
            &mut declared
        } else {
            &mut own
        };
        structs.push(record.clone());
        if self.has_secret() {
            structs.push(format!("{record}WithoutSecrets"));
        }
        for field in &self.fields {
            if let Some((name, _)) = &field.value_enum {
                structs.push(name.clone());
            }
        }
        if self.describe.createable {
            own.push(format!("New{record}"));
        }
        own.push(format!("{record}Field"));
        own.push(self.descriptor_name());
        own.push("FIELDS".to_owned());
        if self.child_relationships().next().is_some() {
            own.push("CHILD_RELATIONSHIPS".to_owned());
        }
        (own, declared)
    }

    /// `name` as the module names it: bare in the record module, by its full path in the
    /// declared type's module.
    fn path(&self, name: &str) -> String {
        if !self.absolute {
            return name.to_owned();
        }
        match name {
            "Serialize" | "Deserialize" => format!("serde::{name}"),
            "RecordId" | "KeyPrefix" => format!("crate::record_id::{name}"),
            _ => format!("crate::sobjects::{name}"),
        }
    }

    /// The plan writing the declared type's items, by full paths.
    fn absolute(&self) -> Self {
        Self {
            absolute: true,
            ..self.clone()
        }
    }

    /// The text the declarations generator writes in the declared type's module in place of
    /// the declared struct: the struct from the describe, `<Object>WithoutSecrets` when a
    /// field is secret, and each generated value enum.
    pub(crate) fn declared_items_text(&self) -> String {
        let plan = self.absolute();
        let mut out = String::new();
        plan.write_record(&mut out, false);
        if plan.has_secret() {
            plan.write_without_secrets(&mut out, false);
        }
        for field in &plan.fields {
            if let Some((name, values)) = &field.value_enum {
                plan.write_value_enum(&mut out, field, name, values);
            }
        }
        out
    }

    pub(super) fn has_secret(&self) -> bool {
        self.fields.iter().any(|field| field.secret)
    }

    pub(super) fn picklist_enums(&self) -> usize {
        self.fields
            .iter()
            .filter(|field| field.value_enum.is_some())
            .count()
    }

    pub(super) fn secret_fields(&self) -> usize {
        self.fields.iter().filter(|field| field.secret).count()
    }

    /// The optional dependencies the module's types need.
    pub(super) fn dependencies(&self) -> BTreeSet<OptionalDependency> {
        let mut needed = BTreeSet::new();
        for field in &self.fields {
            if field.secret {
                needed.insert(OptionalDependency::Secrecy);
                continue;
            }
            if field.declared_type.is_some() {
                continue;
            }
            match field.field.field_type.rust_type() {
                RustType::Date => {
                    needed.insert(OptionalDependency::Jiff);
                }
                RustType::Decimal => {
                    needed.insert(OptionalDependency::RustDecimal);
                }
                RustType::MultiPicklist => {
                    needed.insert(OptionalDependency::SerdeWith);
                }
                _ => {}
            }
        }
        needed
    }

    /// The path of the `sobjects` vocabulary, as the module names it.
    fn vocabulary(&self) -> &'static str {
        match self.target {
            SObjectTarget::BusbarSfTypes => "super",
            SObjectTarget::DependentCrate => "::busbar_sf_types::sobjects",
        }
    }

    /// The path of the `struct_reader` module, as the module names it.
    fn struct_reader(&self) -> &'static str {
        match self.target {
            SObjectTarget::BusbarSfTypes => "crate::struct_reader",
            SObjectTarget::DependentCrate => "::busbar_sf_types::struct_reader",
        }
    }

    /// The path of the `record_id` module, as the module names it.
    fn record_id(&self) -> &'static str {
        match self.target {
            SObjectTarget::BusbarSfTypes => "crate::record_id",
            SObjectTarget::DependentCrate => "::busbar_sf_types::record_id",
        }
    }

    /// The module's text, before `rustfmt`.
    pub(super) fn module_text(&self) -> String {
        let mut out = String::new();
        self.write_module_doc(&mut out);
        self.write_imports(&mut out);
        match self.declared {
            Some(declared) => {
                self.write_declared_uses(&mut out, declared);
                let all: Vec<&FieldPlan<'_>> = self.fields.iter().collect();
                self.write_record_impl(&mut out, &self.rust_name, &all);
                if self.has_secret() {
                    let kept: Vec<&FieldPlan<'_>> =
                        self.fields.iter().filter(|field| !field.secret).collect();
                    let name = format!("{}WithoutSecrets", self.rust_name);
                    self.write_record_impl(&mut out, &name, &kept);
                }
            }
            None => {
                self.write_record(&mut out, true);
                if self.has_secret() {
                    self.write_without_secrets(&mut out, true);
                }
            }
        }
        if self.describe.createable {
            self.write_new(&mut out);
        }
        self.write_field_enum(&mut out);
        if self.declared.is_none() {
            for field in &self.fields {
                if let Some((name, values)) = &field.value_enum {
                    self.write_value_enum(&mut out, field, name, values);
                }
            }
        }
        self.write_descriptor(&mut out);
        self.write_references(&mut out);
        self.write_children(&mut out);
        out
    }

    /// The path of the `sobjects` vocabulary from a module inside the record module.
    fn inner_vocabulary(&self) -> &'static str {
        match self.target {
            SObjectTarget::BusbarSfTypes => "super::super",
            SObjectTarget::DependentCrate => "::busbar_sf_types::sobjects",
        }
    }

    /// The `#[cfg]` a relationship type to `peer` sits behind: this object's feature, which
    /// the module is behind too, and `peer`'s.
    fn peer_cfg(&self, peer: &Peer) -> String {
        if peer.feature == self.feature {
            format!("    #[cfg(feature = \"{}\")]\n", self.feature)
        } else {
            format!(
                "    #[cfg(all(feature = \"{}\", feature = \"{}\"))]\n",
                self.feature, peer.feature
            )
        }
    }

    /// The module `references`, when a reference field is typed.
    fn write_references(&self, out: &mut String) {
        let references = self.references();
        if references.is_empty() {
            return;
        }
        let record = &self.rust_name;
        let _ = writeln!(
            out,
            "\n/// The typed references of [`{record}`]: one zero-sized type per reference field \
             whose one target is an object of this crate, behind that object's feature."
        );
        out.push_str("pub mod references {\n");
        for (name, field, peer) in references {
            let cfg = self.peer_cfg(peer);
            let _ = writeln!(
                out,
                "    /// `{}` to `{}`, followed in SOQL as `{name}`.",
                field.field.name, peer.api_name
            );
            let _ = writeln!(
                out,
                "{cfg}    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n    pub struct {name};\n"
            );
            let _ = writeln!(
                out,
                "{cfg}    impl {}::Reference for {name} {{\n        type From = super::{record};\n        \
                 type To = super::super::{}::{};\n        const FIELD: super::{record}Field = \
                 super::{record}Field::{};\n        const RELATIONSHIP_NAME: &'static str = {};\n    }}\n",
                self.inner_vocabulary(),
                peer.module,
                peer.rust_name,
                field.variant,
                string_literal(&name)
            );
        }
        out.push_str("}\n");
    }

    /// The module `children`, when a child relationship is typed.
    fn write_children(&self, out: &mut String) {
        let children = self.children();
        if children.is_empty() {
            return;
        }
        let record = &self.rust_name;
        let _ = writeln!(
            out,
            "\n/// The typed child relationships of [`{record}`]: one zero-sized type per named \
             child relationship whose child is an object of this crate, behind the child's \
             feature."
        );
        out.push_str("pub mod children {\n");
        for (name, peer, variant) in children {
            let cfg = self.peer_cfg(peer);
            let child = format!("super::super::{}::{}", peer.module, peer.rust_name);
            let _ = writeln!(
                out,
                "    /// The `{}` records of a `{}`, as the child subquery `{name}` reads them.",
                peer.api_name, self.describe.name
            );
            let _ = writeln!(
                out,
                "{cfg}    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n    pub struct {name};\n"
            );
            let _ = writeln!(
                out,
                "{cfg}    impl {}::Children for {name} {{\n        type Parent = super::{record};\n        \
                 type Child = {child};\n        const RELATIONSHIP_NAME: &'static str = {};\n        \
                 const FIELD: {child}Field = {child}Field::{variant};\n    }}\n",
                self.inner_vocabulary(),
                string_literal(name)
            );
        }
        out.push_str("}\n");
    }

    /// The `pub use` of the declared struct and of the items written beside it.
    fn write_declared_uses(&self, out: &mut String, declared: &DeclaredRecord) {
        let (_, names) = self.item_names();
        let prefix = match self.target {
            SObjectTarget::BusbarSfTypes => "crate",
            SObjectTarget::DependentCrate => "::busbar_sf_types",
        };
        let _ = writeln!(
            out,
            "pub use {prefix}::{}::{{{}}};\n",
            declared.module,
            names.join(", ")
        );
    }

    fn write_module_doc(&self, out: &mut String) {
        let name = &self.describe.name;
        let api = match self.api {
            SObjectApi::Rest => "",
            SObjectApi::Tooling => " of the Tooling API",
        };
        doc(
            out,
            "",
            "//!",
            &format!(
                "The `{name}` object{api}, generated from its describe at API version {}.",
                self.api_version
            ),
        );
        let record = &self.rust_name;
        if let Some(declared) = self.declared {
            out.push_str("//!\n");
            doc(
                out,
                "",
                "//!",
                &format!(
                    "[`{record}`] is the declared type `{}::{}`, re-exported here with the items \
                     written beside it: one type per object. This module adds the field enum, \
                     the descriptor and `impl Record`.",
                    declared.module, declared.rust_name
                ),
            );
        }
        out.push_str("//!\n//! | Item | |\n//! |---|---|\n");
        let _ = writeln!(
            out,
            "//! | [`{record}`] | the record, read from the server |"
        );
        if self.has_secret() {
            let _ = writeln!(
                out,
                "//! | [`{record}WithoutSecrets`] | the record without its secret fields |"
            );
        }
        if self.describe.createable {
            let _ = writeln!(out, "//! | [`New{record}`] | the fields a create sends |");
        }
        let _ = writeln!(
            out,
            "//! | [`{record}Field`] | one variant per field, with its facts |"
        );
        for field in &self.fields {
            if let Some((value_enum, _)) = &field.value_enum {
                let _ = writeln!(
                    out,
                    "//! | [`{value_enum}`] | the values of `{}` |",
                    field.field.name
                );
            }
        }
        let _ = writeln!(
            out,
            "//! | [`{}`] | the object's facts |",
            self.descriptor_name()
        );
        out.push_str("//!\n");
        let mut paragraph = String::new();
        let enums = self.picklist_enums() > 0;
        match (enums, self.has_secret()) {
            (false, false) => {
                let _ = write!(
                    paragraph,
                    "The object has no restricted picklist and no secret field, so the module \
                     has no `…Value` enum and no `{record}WithoutSecrets`; see \
                     [`ListedValue`]({vocabulary}::ListedValue) and [the secret \
                     rule]({vocabulary}#a-field-that-holds-a-secret) for their shape. ",
                    vocabulary = self.vocabulary_doc_path()
                );
            }
            (true, false) => {
                let _ = write!(
                    paragraph,
                    "{} The object has no secret field, so the module has no \
                     `{record}WithoutSecrets`; see [the secret \
                     rule]({vocabulary}#a-field-that-holds-a-secret) for its shape. ",
                    self.picklist_sentence(),
                    vocabulary = self.vocabulary_doc_path()
                );
            }
            (enumerated, true) => {
                if enumerated {
                    let _ = write!(paragraph, "{} ", self.picklist_sentence());
                }
                let _ = write!(
                    paragraph,
                    "A secret field is a `secrecy::SecretString`, so [`{record}`] is \
                     `Deserialize` only, with a redacted `Debug`; [`{record}WithoutSecrets`] \
                     is the full serde value (see [the secret \
                     rule]({vocabulary}#a-field-that-holds-a-secret)). ",
                    vocabulary = self.vocabulary_doc_path()
                );
            }
        }
        let supplied: Vec<String> = self
            .fields
            .iter()
            .filter(|field| field.secret && field.field.createable)
            .map(|field| format!("`{}`", field.field.name))
            .collect();
        if !self.describe.createable {
            let _ = write!(
                paragraph,
                "The describe says `{}` is not createable, so the module has no `New{record}` \
                 type.",
                self.describe.name
            );
        } else if supplied.is_empty() {
            paragraph.push_str(
                "For an object with a createable secret field, such as \
                 `PackageInstallRequest`, the `New<Object>` type leaves that field out and lists \
                 it in [`NewRecord::SUPPLIED_AT_SEND`]; here that list is empty, and every type \
                 but the field enum is a full serde value.",
            );
        } else {
            let _ = write!(
                paragraph,
                "[`New{record}`] leaves out the createable secret {} and lists {} in \
                 [`NewRecord::SUPPLIED_AT_SEND`].",
                join_and(&supplied),
                if supplied.len() == 1 { "it" } else { "them" }
            );
        }
        doc(out, "", "//!", &paragraph);
        if self
            .fields
            .iter()
            .any(|field| field.field.field_type == DescribeFieldType::DateTime)
        {
            out.push_str("//!\n");
            doc(
                out,
                "",
                "//!",
                &format!(
                    "Every `datetime` field is a {}, which writes three fraction digits when \
                     the millisecond is not zero.",
                    self.vocabulary_link("DateTime")
                ),
            );
        }
        out.push('\n');
    }

    /// The module doc's sentence on the restricted picklists.
    fn picklist_sentence(&self) -> String {
        format!(
            "Each restricted picklist is a closed enum implementing {}, which a create sends; \
             the record holds a {} of it, which keeps any text read.",
            self.vocabulary_link("ListedValue"),
            self.vocabulary_link("Picklist")
        )
    }

    /// The path a doc link names the vocabulary by.
    fn vocabulary_doc_path(&self) -> &'static str {
        match self.target {
            SObjectTarget::BusbarSfTypes => "super",
            SObjectTarget::DependentCrate => "::busbar_sf_types::sobjects",
        }
    }

    /// The names the module imports from the vocabulary and from `record_id`.
    fn imports(&self) -> (BTreeSet<&'static str>, BTreeSet<&'static str>) {
        let mut vocabulary: BTreeSet<&'static str> = BTreeSet::from([
            "FieldType",
            "Record",
            "RecordField",
            "SObjectApi",
            "SObjectDescriptor",
            "SObjectFieldDescriptor",
        ]);
        if self.describe.createable {
            vocabulary.insert("NewRecord");
        }
        let mut record_id: BTreeSet<&'static str> = BTreeSet::new();
        if self.describe.key_prefix.is_some() {
            record_id.insert("KeyPrefix");
        }
        if self.child_relationships().next().is_some() {
            vocabulary.insert("ChildRelationship");
        }
        if self.picklist_enums() > 0 && self.declared.is_none() {
            vocabulary.insert("ListedValue");
            if self.fields.iter().any(|field| {
                field.value_enum.is_some()
                    && field.field.field_type != DescribeFieldType::MultiPicklist
                    && self.checked_type(field, Side::Record).is_none()
            }) {
                vocabulary.insert("Picklist");
            }
        }
        // The record module names a field's type in the record, or, for a declared type
        // whose struct lives elsewhere, only in `New<Object>`.
        let named = |field: &FieldPlan<'_>| {
            !field.secret
                && field.declared_type.is_none()
                && (self.declared.is_none()
                    || (self.describe.createable && field.role != NewFieldRole::Absent))
        };
        for field in &self.fields {
            if !named(field) {
                continue;
            }
            match field.field.field_type.rust_type() {
                RustType::RecordId => {
                    record_id.insert("RecordId");
                }
                RustType::DateTime => {
                    vocabulary.insert("DateTime");
                }
                RustType::Time => {
                    vocabulary.insert("TimeOfDay");
                }
                RustType::Address => {
                    vocabulary.insert("Address");
                }
                RustType::Location => {
                    vocabulary.insert("Location");
                }
                _ => {}
            }
        }
        (vocabulary, record_id)
    }

    /// A doc link to the vocabulary item `name`: by its name when the module imports it, by
    /// its path otherwise.
    fn vocabulary_link(&self, name: &str) -> String {
        if self.imports().0.contains(name) {
            format!("[`{name}`]")
        } else {
            format!("[`{name}`]({}::{name})", self.vocabulary_doc_path())
        }
    }

    fn write_imports(&self, out: &mut String) {
        out.push_str("use serde::{Deserialize, Serialize};\n\n");
        let (vocabulary, record_id) = self.imports();
        let list = |names: &BTreeSet<&str>| names.iter().copied().collect::<Vec<_>>().join(", ");
        let _ = writeln!(out, "use {}::{{{}}};", self.vocabulary(), list(&vocabulary));
        if !record_id.is_empty() {
            let _ = writeln!(out, "use {}::{{{}}};", self.record_id(), list(&record_id));
        }
        out.push('\n');
    }

    /// The named child relationships, ordered by relationship name.
    fn child_relationships(
        &self,
    ) -> impl Iterator<Item = (&'a str, &'a super::DescribeChildRelationship)> {
        let mut named: Vec<(&'a str, &'a super::DescribeChildRelationship)> = self
            .describe
            .child_relationships
            .iter()
            .filter_map(|child| child.relationship_name.as_deref().map(|name| (name, child)))
            .collect();
        named.sort_by(|a, b| a.0.cmp(b.0));
        named.dedup_by(|a, b| a.0 == b.0);
        named.into_iter()
    }

    /// The checked value type of `field` on `side`, when its [`VALUE_TYPE_FIELDS`] entry
    /// applies there.
    fn checked_type(&self, field: &FieldPlan<'_>, side: Side) -> Option<ValueType> {
        let (value_type, scope) = field.value_type?;
        let applies = match scope {
            ValueTypeScope::RecordAndNew => true,
            ValueTypeScope::NewOnly => side == Side::New,
            ValueTypeScope::RecordOnly => side == Side::Record,
        };
        applies.then_some(value_type)
    }

    /// The path generated code names `value_type` by.
    fn checked_path(&self, value_type: ValueType) -> String {
        let path = value_type.rust_path();
        match (self.target, self.absolute) {
            (SObjectTarget::DependentCrate, false) => path.to_owned(),
            _ => path.replacen("::busbar_sf_types::", "crate::", 1),
        }
    }

    /// The Rust type of `field` inside its `Option`, on `side`.
    fn value_type(&self, field: &FieldPlan<'_>, side: Side) -> String {
        if field.secret {
            return "secrecy::SecretString".to_owned();
        }
        if let Some(declared) = &field.declared_type {
            return declared.clone();
        }
        if let Some(checked) = self.checked_type(field, side) {
            return self.checked_path(checked);
        }
        if let Some((name, _)) = &field.value_enum {
            return match (field.field.field_type, side) {
                (DescribeFieldType::MultiPicklist, Side::New) => format!("Vec<{name}>"),
                (DescribeFieldType::MultiPicklist, Side::Record) => "Vec<String>".to_owned(),
                (_, Side::New) => name.clone(),
                (_, Side::Record) => format!("{}<{name}>", self.path("Picklist")),
            };
        }
        match field.field.field_type.rust_type() {
            RustType::RecordId => self.path("RecordId"),
            RustType::Bool => "bool".to_owned(),
            RustType::String | RustType::Picklist => "String".to_owned(),
            RustType::MultiPicklist => "Vec<String>".to_owned(),
            RustType::I32 => "i32".to_owned(),
            RustType::I64 => "i64".to_owned(),
            RustType::F64 => "f64".to_owned(),
            RustType::Decimal => "rust_decimal::Decimal".to_owned(),
            RustType::Date => "jiff::civil::Date".to_owned(),
            RustType::DateTime => self.path("DateTime"),
            RustType::Time => self.path("TimeOfDay"),
            RustType::Secret => "secrecy::SecretString".to_owned(),
            RustType::Address => self.path("Address"),
            RustType::Location => self.path("Location"),
            RustType::Json | RustType::ComplexValue => "serde_json::Value".to_owned(),
        }
    }

    /// The attributes beside `#[serde(…)]` that a field of `field`'s type needs; `schema` is
    /// whether the struct derives `JsonSchema`, and `side` the struct's side.
    fn adapter_attributes(
        &self,
        field: &FieldPlan<'_>,
        schema: bool,
        side: Side,
        out: &mut String,
    ) {
        if field.secret || field.value_type.is_some() {
            return;
        }
        let schema_with = |out: &mut String, with: &str| {
            if schema {
                let _ = writeln!(
                    out,
                    "    #[cfg_attr(feature = \"schemars\", schemars({with}))]"
                );
            }
        };
        match field.field.field_type.rust_type() {
            RustType::MultiPicklist => {
                let item = match (&field.value_enum, side) {
                    (Some((name, _)), Side::New) => name.as_str(),
                    _ => "String",
                };
                let _ = writeln!(
                    out,
                    "    #[serde_as(as = \"Option<serde_with::StringWithSeparator<serde_with::formats::SemicolonSeparator, {item}>>\")]"
                );
                schema_with(out, "with = \"Option<String>\"");
            }
            RustType::Decimal => schema_with(out, "with = \"Option<f64>\""),
            RustType::Date => {
                schema_with(
                    out,
                    "with = \"Option<String>\", extend(\"format\" = \"date\")",
                );
            }
            _ => {}
        }
    }

    /// Whether a struct holds a `multipicklist` field, which `serde_as` reads.
    fn uses_serde_as(&self, fields: &[&FieldPlan<'_>]) -> bool {
        fields.iter().any(|field| {
            !field.secret && field.field.field_type.rust_type() == RustType::MultiPicklist
        })
    }

    /// Whether the `Deserialize` of a struct of `fields` is written rather than derived. A
    /// struct with a `multipicklist` field keeps the derive, which reads its adapter.
    fn writes_deserialize(&self, fields: &[&FieldPlan<'_>]) -> bool {
        fields.len() > DERIVED_FIELDS_LIMIT && !self.uses_serde_as(fields)
    }

    /// `derive`, a `#[derive(…)]` line, less `Deserialize` when that is `written`.
    fn without_deserialize(&self, derive: String, written: bool) -> String {
        if written {
            derive.replace(&format!(", {}", self.path("Deserialize")), "")
        } else {
            derive
        }
    }

    /// What a field holds, for its doc comment: `a reference to `User``.
    fn holds(&self, field: &FieldPlan<'_>) -> String {
        let facts = field.field;
        if field.secret {
            return "a secret, which `Debug` never writes".to_owned();
        }
        if let Some(declared) = &field.declared_type {
            return format!("a `{declared}`, the declared type");
        }
        if let Some((name, _)) = &field.value_enum {
            return match facts.field_type {
                DescribeFieldType::MultiPicklist => format!("values of [`{name}`]"),
                _ => format!("one of [`{name}`]"),
            };
        }
        match facts.field_type {
            DescribeFieldType::Id => "the record's ID".to_owned(),
            DescribeFieldType::Reference => {
                let targets: Vec<String> = facts
                    .reference_to
                    .iter()
                    .map(|target| format!("`{target}`"))
                    .collect();
                if targets.is_empty() {
                    "a reference".to_owned()
                } else {
                    format!("a reference to {}", join_or(&targets))
                }
            }
            DescribeFieldType::Boolean => "`true` or `false`".to_owned(),
            DescribeFieldType::String => sized("text", facts.length),
            DescribeFieldType::TextArea => sized("long text", facts.length),
            DescribeFieldType::Picklist => "a picklist value, as text".to_owned(),
            DescribeFieldType::MultiPicklist => "picklist values".to_owned(),
            DescribeFieldType::Combobox => "text, or one of its suggested values".to_owned(),
            DescribeFieldType::Int | DescribeFieldType::Long => "a whole number".to_owned(),
            DescribeFieldType::Double => "a number".to_owned(),
            DescribeFieldType::Currency => "an amount of money".to_owned(),
            DescribeFieldType::Percent => "a percentage".to_owned(),
            DescribeFieldType::Date => "a date".to_owned(),
            DescribeFieldType::DateTime => "an instant".to_owned(),
            DescribeFieldType::Time => "a time of day".to_owned(),
            DescribeFieldType::Url => "a URL".to_owned(),
            DescribeFieldType::Email => "an email address".to_owned(),
            DescribeFieldType::Phone => "a phone number".to_owned(),
            DescribeFieldType::EncryptedString => "a secret".to_owned(),
            DescribeFieldType::Base64 => "the URL of its content".to_owned(),
            DescribeFieldType::Address => "an address".to_owned(),
            DescribeFieldType::Location => "a geolocation".to_owned(),
            DescribeFieldType::AnyType => "a value of any type".to_owned(),
            DescribeFieldType::ComplexValue => "a structured value, a `serde_json::Value` today; \
                                                 holding its metadata type is a later slice"
                .to_owned(),
            DescribeFieldType::Json => "JSON".to_owned(),
        }
    }

    /// The record's doc comment of `field`.
    fn record_field_doc(&self, field: &FieldPlan<'_>) -> String {
        let facts = field.field;
        let mut text = format!("`{}`: {}", facts.name, self.holds(field));
        if facts.field_type == DescribeFieldType::Reference {
            if let Some(relationship) = &facts.relationship_name {
                let _ = write!(text, " (relationship `{relationship}`)");
            }
        }
        text.push_str(". ");
        let update = if facts.updateable {
            "updateable."
        } else {
            "not updateable."
        };
        if !facts.createable && !facts.updateable {
            text.push_str("Set by Salesforce.");
        } else if !facts.createable {
            let _ = write!(text, "Set by Salesforce on create; {update}");
        } else if field.role == NewFieldRole::Required {
            let _ = write!(text, "Required on create; {update}");
        } else {
            let _ = write!(text, "Set on create; {update}");
        }
        text
    }

    fn write_struct_fields(&self, out: &mut String, fields: &[&FieldPlan<'_>], schema: bool) {
        if self.absolute {
            for member in self.declared.iter().flat_map(|d| &d.extra_members) {
                let _ = writeln!(
                    out,
                    "    /// `{}`: kept from the declaration; the describe does not list it.",
                    member.wire_name
                );
                if member.optional {
                    let _ = writeln!(
                        out,
                        "    #[serde(rename = \"{}\", default, skip_serializing_if = \"Option::is_none\")]",
                        member.wire_name
                    );
                } else {
                    let _ = writeln!(
                        out,
                        "    #[serde(rename = \"{}\", default)]",
                        member.wire_name
                    );
                }
                let _ = writeln!(out, "    pub {}: {},", member.ident, member.rust_type);
            }
        }
        for field in fields {
            doc(out, "    ", "///", &self.record_field_doc(field));
            self.adapter_attributes(field, schema, Side::Record, out);
            let _ = writeln!(
                out,
                "    #[serde(rename = \"{}\", default, skip_serializing_if = \"Option::is_none\")]",
                field.field.name
            );
            let _ = writeln!(
                out,
                "    pub {}: Option<{}>,",
                field.ident,
                self.value_type(field, Side::Record)
            );
        }
    }

    /// The `#[derive(…)]` line of a full serde value of `equality`, with `Default` unless
    /// `no_default`.
    fn serde_derive(&self, equality: Equality, no_default: bool) -> String {
        let default = if no_default { "" } else { "Default, " };
        format!(
            "#[derive(Debug, Clone, {}{default}{}, {})]\n",
            Self::equality_derives(equality),
            self.path("Serialize"),
            self.path("Deserialize")
        )
    }

    fn write_record(&self, out: &mut String, with_impl: bool) {
        let record = &self.rust_name;
        let name = &self.describe.name;
        match &self.describe.key_prefix {
            Some(prefix) => {
                let _ = writeln!(out, "/// A `{name}` record (key prefix `{prefix}`).");
            }
            None => {
                let _ = writeln!(out, "/// A `{name}` record.");
            }
        }
        out.push_str("///\n");
        doc(
            out,
            "",
            "///",
            "Every field is an `Option`, so a record read with only some of its fields \
             deserializes.",
        );
        if self.has_secret() {
            out.push_str("///\n");
            let secrets: Vec<String> = self
                .fields
                .iter()
                .filter(|field| field.secret)
                .map(|field| format!("`{}`", field.field.name))
                .collect();
            doc(
                out,
                "",
                "///",
                &format!(
                    "It holds the secret {} and so is `Deserialize` only, with a redacted \
                     `Debug`; [`{record}WithoutSecrets`] is the full serde value.",
                    join_and(&secrets)
                ),
            );
        }
        self.write_record_example(out);
        let all: Vec<&FieldPlan<'_>> = self.fields.iter().collect();
        if self.uses_serde_as(&all) {
            out.push_str("#[serde_with::serde_as]\n");
        }
        let written = self.writes_deserialize(&all) && !self.has_secret();
        if self.has_secret() {
            let _ = writeln!(
                out,
                "#[derive(Debug, Clone, Default, {})]",
                self.path("Deserialize")
            );
        } else {
            let derive = self.serde_derive(self.equality(&all, Side::Record), false);
            out.push_str(&self.without_deserialize(derive, written));
            out.push_str("#[cfg_attr(feature = \"schemars\", derive(schemars::JsonSchema))]\n");
        }
        out.push_str("#[non_exhaustive]\n");
        let _ = writeln!(out, "pub struct {record} {{");
        self.write_struct_fields(out, &all, !self.has_secret());
        out.push_str("}\n\n");
        if written {
            let fields: Vec<ReadField<'_>> = all
                .iter()
                .map(|field| ReadField {
                    ident: &field.ident,
                    wire: &field.field.name,
                    required: false,
                })
                .collect();
            write_deserialize(
                out,
                self.struct_reader(),
                record,
                "Self::default()",
                &fields,
            );
        }
        if with_impl {
            self.write_record_impl(out, record, &all);
        }
    }

    fn write_record_example(&self, out: &mut String) {
        if self.target != SObjectTarget::BusbarSfTypes || self.absolute {
            return;
        }
        let record = &self.rust_name;
        let name = &self.describe.name;
        let Some(id) = self.fields.iter().find(|field| field.field.name == "Id") else {
            return;
        };
        let _ = write!(
            out,
            "///\n/// # Examples\n///\n/// ```\n/// use busbar_sf_types::{}::{record};\n///\n\
             /// let record: {record} =\n///     serde_json::from_str(r#\"{{\"attributes\": {{\"type\": \"{name}\"}}}}\"#)?;\n\
             /// assert!(record.{}.is_none());\n/// # Ok::<(), serde_json::Error>(())\n/// ```\n",
            self.module_path(),
            id.ident
        );
    }

    fn write_record_impl(&self, out: &mut String, record: &str, fields: &[&FieldPlan<'_>]) {
        let field_enum = format!("{}Field", self.rust_name);
        let _ = writeln!(out, "impl Record for {record} {{");
        let _ = writeln!(
            out,
            "    const DESCRIPTOR: &'static SObjectDescriptor = &{};",
            self.descriptor_name()
        );
        let _ = writeln!(out, "    type Field = {field_enum};");
        if fields.len() == self.fields.len() {
            let _ = writeln!(
                out,
                "    const FIELDS: &'static [{field_enum}] = {field_enum}::ALL;"
            );
        } else {
            let _ = writeln!(out, "    const FIELDS: &'static [{field_enum}] = &[");
            for field in fields {
                let _ = writeln!(out, "        {field_enum}::{},", field.variant);
            }
            out.push_str("    ];\n");
        }
        out.push_str("}\n\n");
    }

    fn write_without_secrets(&self, out: &mut String, with_impl: bool) {
        let record = &self.rust_name;
        let kept: Vec<&FieldPlan<'_>> = self.fields.iter().filter(|field| !field.secret).collect();
        let secrets: Vec<String> = self
            .fields
            .iter()
            .filter(|field| field.secret)
            .map(|field| format!("`{}`", field.field.name))
            .collect();
        doc(
            out,
            "",
            "///",
            &format!(
                "A `{}` record without its secret {}: a full serde value, which can be written \
                 to a log or a response.",
                self.describe.name,
                join_and(&secrets)
            ),
        );
        out.push_str("///\n");
        doc(
            out,
            "",
            "///",
            &format!(
                "It reads the same reply as [`{record}`] and skips the secret, so the secret \
                 never reaches it."
            ),
        );
        if self.uses_serde_as(&kept) {
            out.push_str("#[serde_with::serde_as]\n");
        }
        out.push_str(&self.serde_derive(self.equality(&kept, Side::Record), false));
        out.push_str("#[cfg_attr(feature = \"schemars\", derive(schemars::JsonSchema))]\n");
        out.push_str("#[non_exhaustive]\n");
        let _ = writeln!(out, "pub struct {record}WithoutSecrets {{");
        self.write_struct_fields(out, &kept, true);
        out.push_str("}\n\n");
        if with_impl {
            self.write_record_impl(out, &format!("{record}WithoutSecrets"), &kept);
        }
    }

    fn write_new(&self, out: &mut String) {
        let record = &self.rust_name;
        let name = &self.describe.name;
        let kept: Vec<&FieldPlan<'_>> = self
            .fields
            .iter()
            .filter(|field| field.role != NewFieldRole::Absent)
            .collect();
        let required: Vec<&FieldPlan<'_>> = kept
            .iter()
            .copied()
            .filter(|field| field.role == NewFieldRole::Required)
            .collect();
        let supplied: Vec<&FieldPlan<'_>> = self
            .fields
            .iter()
            .filter(|field| field.secret && field.field.createable)
            .collect();
        let _ = writeln!(out, "/// The fields a create of a `{name}` sends.");
        let mut sentences = Vec::new();
        let names = |fields: &[&FieldPlan<'_>]| -> Vec<String> {
            fields
                .iter()
                .map(|field| format!("`{}`", field.field.name))
                .collect()
        };
        if !required.is_empty() {
            sentences.push(format!("{} must be given.", join_and(&names(&required))));
        }
        if !supplied.is_empty() {
            sentences.push(format!(
                "The secret {} is left out: the crate that sends the create supplies it.",
                join_and(&names(&supplied))
            ));
        }
        if !sentences.is_empty() {
            out.push_str("///\n");
            doc(out, "", "///", &sentences.join(" "));
        }
        if self.uses_serde_as(&kept) {
            out.push_str("#[serde_with::serde_as]\n");
        }
        let written = self.writes_deserialize(&kept);
        let derive = self.serde_derive(self.equality(&kept, Side::New), !required.is_empty());
        out.push_str(&self.without_deserialize(derive, written));
        out.push_str("#[cfg_attr(feature = \"schemars\", derive(schemars::JsonSchema))]\n");
        out.push_str("#[non_exhaustive]\n");
        let _ = writeln!(out, "pub struct New{record} {{");
        for field in &kept {
            let mut text = format!("`{}`: {}", field.field.name, self.holds(field));
            text.push('.');
            if field.role == NewFieldRole::Required {
                text.push_str(" Required.");
            }
            doc(out, "    ", "///", &text);
            self.adapter_attributes_new(field, out);
            if field.role == NewFieldRole::Required {
                let _ = writeln!(out, "    #[serde(rename = \"{}\")]", field.field.name);
                let _ = writeln!(
                    out,
                    "    pub {}: {},",
                    field.ident,
                    self.value_type(field, Side::New)
                );
            } else {
                let _ = writeln!(
                    out,
                    "    #[serde(rename = \"{}\", default, skip_serializing_if = \"Option::is_none\")]",
                    field.field.name
                );
                let _ = writeln!(
                    out,
                    "    pub {}: Option<{}>,",
                    field.ident,
                    self.value_type(field, Side::New)
                );
            }
        }
        out.push_str("}\n\n");
        if written {
            let fields: Vec<ReadField<'_>> = kept
                .iter()
                .map(|field| ReadField {
                    ident: &field.ident,
                    wire: &field.field.name,
                    required: field.role == NewFieldRole::Required,
                })
                .collect();
            // A required field's type has a `Default` or the generated crate does not compile.
            let unset: Vec<String> = fields
                .iter()
                .map(|field| format!("{}: Default::default(),", field.ident))
                .collect();
            let unset = format!("Self {{ {} }}", unset.join(" "));
            let new = format!("New{record}");
            write_deserialize(out, self.struct_reader(), &new, &unset, &fields);
        }
        let _ = writeln!(out, "impl New{record} {{");
        out.push_str(
            "    /// Returns a create with the required fields, in describe order, and no other \
             field.\n",
        );
        out.push_str("    #[must_use]\n");
        if required.len() > 7 {
            out.push_str(
                "    #[expect(\n        clippy::too_many_arguments,\n        reason = \"one \
                 parameter per required field of the describe, in describe order\"\n    )]\n",
            );
        }
        let parameters: Vec<String> = required
            .iter()
            .map(|field| format!("{}: {}", field.ident, self.value_type(field, Side::New)))
            .collect();
        let _ = writeln!(out, "    pub fn new({}) -> Self {{", parameters.join(", "));
        out.push_str("        Self {\n");
        for field in &kept {
            if field.role == NewFieldRole::Required {
                let _ = writeln!(out, "            {},", field.ident);
            } else {
                let _ = writeln!(out, "            {}: None,", field.ident);
            }
        }
        out.push_str("        }\n    }\n}\n\n");
        let _ = writeln!(out, "impl NewRecord for New{record} {{");
        let _ = writeln!(out, "    type Record = {record};");
        let field_enum = format!("{record}Field");
        if supplied.is_empty() {
            let _ = writeln!(
                out,
                "    const SUPPLIED_AT_SEND: &'static [{field_enum}] = &[];"
            );
        } else {
            let _ = writeln!(
                out,
                "    const SUPPLIED_AT_SEND: &'static [{field_enum}] = &["
            );
            for field in &supplied {
                let _ = writeln!(out, "        {field_enum}::{},", field.variant);
            }
            out.push_str("    ];\n");
        }
        out.push_str("}\n\n");
    }

    /// [`adapter_attributes`](Self::adapter_attributes) for a field of `New<Object>`, whose
    /// required fields are not an `Option`.
    fn adapter_attributes_new(&self, field: &FieldPlan<'_>, out: &mut String) {
        if field.role != NewFieldRole::Required {
            self.adapter_attributes(field, true, Side::New, out);
            return;
        }
        if field.value_type.is_some() {
            return;
        }
        match field.field.field_type.rust_type() {
            RustType::MultiPicklist => {
                let item = field
                    .value_enum
                    .as_ref()
                    .map_or("String", |(name, _)| name.as_str());
                let _ = writeln!(
                    out,
                    "    #[serde_as(as = \"serde_with::StringWithSeparator<serde_with::formats::SemicolonSeparator, {item}>\")]"
                );
                let _ = writeln!(
                    out,
                    "    #[cfg_attr(feature = \"schemars\", schemars(with = \"String\"))]"
                );
            }
            RustType::Decimal => {
                let _ = writeln!(
                    out,
                    "    #[cfg_attr(feature = \"schemars\", schemars(with = \"f64\"))]"
                );
            }
            RustType::Date => {
                let _ = writeln!(
                    out,
                    "    #[cfg_attr(feature = \"schemars\", schemars(with = \"String\", \
                     extend(\"format\" = \"date\")))]"
                );
            }
            _ => {}
        }
    }

    fn write_field_enum(&self, out: &mut String) {
        let field_enum = format!("{}Field", self.rust_name);
        let _ = writeln!(
            out,
            "/// A field of `{}`, serialized as its API name.",
            self.describe.name
        );
        out.push_str("///\n");
        let _ = writeln!(
            out,
            "/// Variant `n` is field `n` of [`{}`]`.fields`.",
            self.descriptor_name()
        );
        out.push_str(
            "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, \
             Deserialize)]\n",
        );
        out.push_str("#[cfg_attr(feature = \"schemars\", derive(schemars::JsonSchema))]\n");
        out.push_str("#[non_exhaustive]\n");
        let _ = writeln!(out, "pub enum {field_enum} {{");
        for field in &self.fields {
            let _ = writeln!(out, "    /// `{}`.", field.field.name);
            let _ = writeln!(out, "    #[serde(rename = \"{}\")]", field.field.name);
            let _ = writeln!(out, "    {},", field.variant);
        }
        out.push_str("}\n\n");
        let _ = writeln!(out, "impl RecordField for {field_enum} {{");
        let _ = writeln!(out, "    type Record = {};", self.rust_name);
        out.push_str("    const ALL: &'static [Self] = &[\n");
        for field in &self.fields {
            let _ = writeln!(out, "        Self::{},", field.variant);
        }
        out.push_str("    ];\n\n");
        out.push_str("    fn descriptor(self) -> &'static SObjectFieldDescriptor {\n");
        out.push_str("        match self {\n");
        for (index, field) in self.fields.iter().enumerate() {
            let _ = writeln!(
                out,
                "            Self::{} => &FIELDS[{index}],",
                field.variant
            );
        }
        out.push_str("        }\n    }\n}\n\n");
    }

    fn write_value_enum(
        &self,
        out: &mut String,
        field: &FieldPlan<'_>,
        name: &str,
        values: &[(String, String)],
    ) {
        doc(
            out,
            "",
            "///",
            &format!(
                "A value of `{}.{}`, a restricted picklist.",
                self.describe.name, field.field.name
            ),
        );
        out.push_str("///\n");
        let listed_value = self.path("ListedValue");
        let picklist = self.path("Picklist");
        doc(
            out,
            "",
            "///",
            &format!(
                "A closed [`{listed_value}`]: one variant per value the describe lists and no \
                 other, as a create sends it. The record holds a [`{picklist}`] of it, which \
                 also keeps text a newer release adds."
            ),
        );
        let _ = writeln!(
            out,
            "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, {}, {})]",
            self.path("Serialize"),
            self.path("Deserialize")
        );
        out.push_str("#[cfg_attr(feature = \"schemars\", derive(schemars::JsonSchema))]\n");
        out.push_str("#[non_exhaustive]\n");
        let _ = writeln!(out, "pub enum {name} {{");
        for (variant, value) in values {
            let _ = writeln!(out, "    /// `{value}`.");
            let _ = writeln!(out, "    #[serde(rename = {})]", string_literal(value));
            let _ = writeln!(out, "    {variant},");
        }
        out.push_str("}\n\n");
        let _ = writeln!(out, "impl {listed_value} for {name} {{");
        let listed: Vec<String> = values
            .iter()
            .map(|(variant, _)| format!("Self::{variant}"))
            .collect();
        let _ = writeln!(
            out,
            "    const LISTED: &'static [Self] = &[{}];\n",
            listed.join(", ")
        );
        out.push_str("    fn as_str(self) -> &'static str {\n        match self {\n");
        for (variant, value) in values {
            let _ = writeln!(
                out,
                "            Self::{variant} => {},",
                string_literal(value)
            );
        }
        out.push_str("        }\n    }\n}\n\n");
        if field.field.field_type == DescribeFieldType::MultiPicklist {
            let _ = writeln!(
                out,
                "impl std::fmt::Display for {name} {{\n    fn fmt(&self, f: &mut \
                 std::fmt::Formatter<'_>) -> std::fmt::Result {{\n        \
                 f.write_str({listed_value}::as_str(*self))\n    }}\n}}\n"
            );
            let _ = writeln!(
                out,
                "impl std::str::FromStr for {name} {{\n    type Err = \
                 serde::de::value::Error;\n\n    fn from_str(text: &str) -> Result<Self, \
                 Self::Err> {{\n        <Self as {listed_value}>::from_wire(text).ok_or_else(|| \
                 <serde::de::value::Error as serde::de::Error>::custom(\"not a listed \
                 value\"))\n    }}\n}}\n"
            );
        }
    }

    fn write_descriptor(&self, out: &mut String) {
        let describe = self.describe;
        let _ = writeln!(out, "/// The facts of `{}`.", describe.name);
        let _ = writeln!(
            out,
            "pub static {}: SObjectDescriptor = SObjectDescriptor::new(",
            self.descriptor_name()
        );
        let _ = writeln!(
            out,
            "    {},\n    {},\n    {},\n    {},\n    SObjectApi::{:?},\n)",
            string_literal(&describe.name),
            string_literal(&self.rust_name),
            string_literal(&self.module_path()),
            string_literal(&self.feature),
            self.api
        );
        if let Some(prefix) = &describe.key_prefix {
            let _ = writeln!(
                out,
                ".with_key_prefix(KeyPrefix::from_static({}))",
                string_literal(prefix)
            );
        }
        for (name, value) in [
            ("createable", describe.createable),
            ("updateable", describe.updateable),
            ("deletable", describe.deletable),
            ("queryable", describe.queryable),
            ("retrieveable", describe.retrieveable),
            ("searchable", describe.searchable),
            ("triggerable", describe.triggerable),
            ("undeletable", describe.undeletable),
            ("replicateable", describe.replicateable),
        ] {
            if value {
                let _ = writeln!(out, ".with_{name}(true)");
            }
        }
        for (name, value) in [
            ("associate_entity_type", &describe.associate_entity_type),
            ("associate_parent_entity", &describe.associate_parent_entity),
        ] {
            if let Some(value) = value {
                let _ = writeln!(out, ".with_{name}({})", string_literal(value));
            }
        }
        out.push_str(".with_fields(&FIELDS)");
        let children: Vec<_> = self.child_relationships().collect();
        if !children.is_empty() {
            out.push_str("\n.with_child_relationships(&CHILD_RELATIONSHIPS)");
        }
        out.push_str(";\n\n");
        out.push_str("/// The facts of each field, in describe order.\n");
        let _ = writeln!(
            out,
            "static FIELDS: [SObjectFieldDescriptor; {}] = [",
            self.fields.len()
        );
        for field in &self.fields {
            self.write_field_descriptor(out, field);
        }
        out.push_str("];\n");
        if !children.is_empty() {
            out.push_str("\n/// The named child relationships, ordered by relationship name.\n");
            let _ = writeln!(
                out,
                "static CHILD_RELATIONSHIPS: [ChildRelationship; {}] = [",
                children.len()
            );
            for (name, child) in children {
                let _ = write!(
                    out,
                    "    ChildRelationship::new({}, {}, {})",
                    string_literal(name),
                    string_literal(&child.child_sobject),
                    string_literal(&child.field)
                );
                if child.cascade_delete {
                    out.push_str(".with_cascade_delete(true)");
                }
                if child.restricted_delete {
                    out.push_str(".with_restricted_delete(true)");
                }
                out.push_str(",\n");
            }
            out.push_str("];\n");
        }
    }

    fn write_field_descriptor(&self, out: &mut String, field: &FieldPlan<'_>) {
        let facts = field.field;
        let list = |items: &[String]| -> String {
            let quoted: Vec<String> = items.iter().map(|item| string_literal(item)).collect();
            format!("&[{}]", quoted.join(", "))
        };
        let values: Vec<String> = match &field.value_enum {
            Some((_, values)) => values.iter().map(|(_, value)| value.clone()).collect(),
            None if field.declared_type.is_some() && facts.restricted_picklist => facts
                .picklist_values
                .iter()
                .map(|value| value.value.clone())
                .collect(),
            None => Vec::new(),
        };
        let _ = write!(
            out,
            "    SObjectFieldDescriptor::new({}, {}, FieldType::{:?}, {})",
            string_literal(&facts.name),
            string_literal(&field.rust_name),
            facts.field_type,
            string_literal(&facts.soap_type)
        );
        let mut with = |name: &str, value: String| {
            let _ = write!(out, "\n        .with_{name}({value})");
        };
        if let Some(info) = &facts.extra_type_info {
            with("extra_type_info", string_literal(info));
        }
        for (name, value) in [
            ("nillable", facts.nillable),
            ("createable", facts.createable),
            ("updateable", facts.updateable),
            ("defaulted_on_create", facts.defaulted_on_create),
            ("filterable", facts.filterable),
            ("sortable", facts.sortable),
            ("groupable", facts.groupable),
            ("unique", facts.unique),
            ("external_id", facts.external_id),
            ("id_lookup", facts.id_lookup),
            ("calculated", facts.calculated),
            ("encrypted", facts.encrypted),
        ] {
            if value {
                with(name, "true".to_owned());
            }
        }
        for (name, value) in [
            ("length", facts.length),
            ("byte_length", facts.byte_length),
            ("precision", facts.precision),
            ("scale", facts.scale),
            ("digits", facts.digits),
        ] {
            if value != 0 {
                with(name, value.to_string());
            }
        }
        if !facts.reference_to.is_empty() {
            with("reference_to", list(&facts.reference_to));
        }
        if let Some(relationship) = &facts.relationship_name {
            with("relationship_name", string_literal(relationship));
        }
        for (name, value) in [
            ("polymorphic_foreign_key", facts.polymorphic_foreign_key),
            ("cascade_delete", facts.cascade_delete),
            ("restricted_delete", facts.restricted_delete),
        ] {
            if value {
                with(name, "true".to_owned());
            }
        }
        if let Some(compound) = &facts.compound_field_name {
            with("compound_field_name", string_literal(compound));
        }
        if facts.restricted_picklist {
            with("restricted_picklist", "true".to_owned());
        }
        if !values.is_empty() {
            with("picklist_values", list(&values));
        }
        if field.secret {
            with("secret", "true".to_owned());
        }
        out.push_str(",\n");
    }
}

/// `name`, or `name` with the first suffix `<separator>2`, `<separator>3`… that `taken` does
/// not hold; the result is added to `taken`.
fn unique(taken: &mut BTreeSet<String>, name: String, separator: &str) -> String {
    if taken.insert(name.clone()) {
        return name;
    }
    let mut number = 2_usize;
    loop {
        let candidate = format!("{name}{separator}{number}");
        if taken.insert(candidate.clone()) {
            return candidate;
        }
        number += 1;
    }
}

/// `"x"`, `` `a` and `b` ``, or `` `a`, `b` and `c` ``.
fn join_and(items: &[String]) -> String {
    join_with(items, "and")
}

/// `` `a` or `b` ``, or `` `a`, `b` or `c` ``.
fn join_or(items: &[String]) -> String {
    join_with(items, "or")
}

fn join_with(items: &[String], word: &str) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [init @ .., last] => format!("{} {word} {last}", init.join(", ")),
    }
}

/// `text`, with `at most <length> characters` when the describe states a length.
fn sized(text: &str, length: u32) -> String {
    if length == 0 {
        text.to_owned()
    } else {
        format!("{text} of at most {length} characters")
    }
}

/// `text` as a Rust string literal.
pub(super) fn string_literal(text: &str) -> String {
    format!("{text:?}")
}

/// Writes `text` as doc comment lines of `marker` (`///` or `//!`) after `indent`, each line
/// at most [`DOC_WIDTH`] wide unless one word is wider.
pub(super) fn doc(out: &mut String, indent: &str, marker: &str, text: &str) {
    let start = format!("{indent}{marker}");
    let mut line = start.clone();
    for word in text.split_whitespace() {
        if line.len() > start.len() && line.len() + 1 + word.len() > DOC_WIDTH {
            out.push_str(&line);
            out.push('\n');
            line = start.clone();
        }
        line.push(' ');
        line.push_str(word);
    }
    if line.len() > start.len() {
        out.push_str(&line);
        out.push('\n');
    }
}
