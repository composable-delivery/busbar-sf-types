//! The walk of a document against its type that writes the document's canonical form.
//!
//! Each element gives a [`Form`]: its text with every unclassified list in document order,
//! and, when it holds an unclassified list of more than one item, its text with the items of
//! each such list sorted. The walk records each such list by its schema path, and records a
//! [`Problem`] instead of a form wherever the document does not hold together with its type.

use super::error::{Problem, ProblemKind};
use super::options::Options;
use super::scalar::{boolean, collapse, decimal, decode_text, integer, is_xml_space, quote};
use crate::descriptor::{
    catalog, FieldDescriptor, FieldTarget, ListSemantics, Multiplicity, ScalarKind, TypeDescriptor,
    TypeKind, UNDECLARED_MAX_DEPTH,
};
use crate::document::{Child, Element};
use crate::temporal_value::TemporalValue;
use quick_xml::events::BytesStart;
use std::collections::BTreeMap;

/// The namespace of the attributes `xsi:type` and `xsi:nil`.
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The namespace the prefix `xml` is bound to.
const XML: &str = "http://www.w3.org/XML/1998/namespace";

/// The canonical text of an element.
#[derive(Debug, Clone)]
pub(super) struct Form {
    /// The text with every list in the order the form keeps: unclassified lists in document
    /// order.
    pub(super) ordered: String,
    /// The text with the items of every unclassified list sorted; `None` when it is
    /// [`ordered`](Self::ordered).
    pub(super) free: Option<String>,
}

impl Form {
    fn of(text: String) -> Self {
        Self {
            ordered: text,
            free: None,
        }
    }

    pub(super) fn free(&self) -> &str {
        self.free.as_deref().unwrap_or(&self.ordered)
    }
}

/// An element's form, and, for an element of a type with fields, the form of each field it
/// holds, by wire name.
struct Node {
    form: Form,
    fields: BTreeMap<String, Form>,
}

/// What an element is read as.
#[derive(Debug, Clone, Copy)]
enum Expect {
    /// A generated type with fields.
    Struct(&'static TypeDescriptor),
    /// A generated enum.
    Enum(&'static TypeDescriptor),
    /// A scalar.
    Scalar(ScalarKind),
}

impl Expect {
    fn of(target: FieldTarget) -> Option<Self> {
        match target {
            FieldTarget::Type(target) => {
                let target = target.get();
                Some(if target.kind() == TypeKind::Enum {
                    Self::Enum(target)
                } else {
                    Self::Struct(target)
                })
            }
            FieldTarget::Scalar(kind) => Some(Self::Scalar(kind)),
            FieldTarget::Untyped => None,
        }
    }
}

/// The occurrences of the unclassified lists of more than one item at one schema path: for
/// each, the digest of its items in document order and the digest of its items sorted.
pub(super) type Lists = BTreeMap<String, Vec<([u8; 32], [u8; 32])>>;

/// The state of one walk.
pub(super) struct Walk<'o> {
    options: &'o Options,
    pub(super) problems: Vec<Problem>,
    pub(super) lists: Lists,
    /// The namespace bindings in scope, outermost first.
    scopes: Vec<(String, String)>,
    /// The namespace every element must be in: the root element's.
    pub(super) namespace: String,
}

/// A position in the document: the path a [`Problem`] states, and the schema path an
/// unclassified list is recorded under.
#[derive(Debug, Clone)]
pub(super) struct At {
    pub(super) path: String,
    pub(super) schema: String,
    pub(super) depth: usize,
}

impl At {
    pub(super) fn root(name: &str) -> Self {
        Self {
            path: name.to_owned(),
            schema: name.to_owned(),
            depth: 0,
        }
    }

    fn field(&self, name: &str) -> Self {
        Self {
            path: format!("{}/{name}", self.path),
            schema: format!("{}/{name}", self.schema),
            depth: self.depth + 1,
        }
    }

    fn item(&self, index: usize) -> Self {
        Self {
            path: format!("{}[{index}]", self.path),
            ..self.clone()
        }
    }
}

/// The attributes of a tag that are part of its form.
#[derive(Default)]
struct Attributes {
    /// The `xsi:type`, resolved to a namespace and a local name.
    xsi_type: Option<(String, String)>,
    /// Whether `xsi:nil` is true.
    nil: bool,
    /// The other attributes, by name, with their normalised values.
    plain: Vec<(String, String)>,
}

impl<'o> Walk<'o> {
    pub(super) fn new(options: &'o Options) -> Self {
        Self {
            options,
            problems: Vec::new(),
            lists: Lists::new(),
            scopes: Vec::new(),
            namespace: String::new(),
        }
    }

    /// Returns a walk of its own with the namespace bindings and the namespace of this one.
    pub(super) fn fork(&self) -> Self {
        Self {
            options: self.options,
            problems: Vec::new(),
            lists: Lists::new(),
            scopes: self.scopes.clone(),
            namespace: self.namespace.clone(),
        }
    }

    fn problem(&mut self, at: &At, kind: ProblemKind) {
        self.problems.push(Problem {
            path: at.path.clone(),
            kind,
        });
    }

    /// Binds the namespace declarations of the element's tag, takes the namespace of the root
    /// element from it, and returns the form of the element read as `descriptor`. The bindings
    /// of every ancestor of `element` must already be in scope, through
    /// [`enter`](Self::enter).
    pub(super) fn root(
        &mut self,
        element: Element<'_>,
        descriptor: &'static TypeDescriptor,
        at: &At,
    ) -> Option<Form> {
        let depth = self.scopes.len();
        let start = self.tag(element, at)?;
        self.bind(&start, at);
        let namespace = self.element_namespace(element, at)?;
        self.namespace = namespace;
        let form = self
            .attributes_then_content(element, &start, Expect::Struct(descriptor), None, at)
            .map(|node| node.form);
        self.scopes.truncate(depth);
        form
    }

    /// Binds the namespace declarations of `element`, an ancestor of the element a walk
    /// starts at, and sets the namespace elements must be in when it is the root.
    pub(super) fn enter(&mut self, element: Element<'_>, at: &At, root: bool) -> Option<()> {
        let start = self.tag(element, at)?;
        self.bind(&start, at);
        if root {
            self.namespace = self.element_namespace(element, at)?;
        }
        Some(())
    }

    fn tag<'e>(&mut self, element: Element<'e>, at: &At) -> Option<BytesStart<'e>> {
        let open = element.open_tag();
        let inner = open
            .strip_prefix('<')
            .and_then(|inner| inner.strip_suffix('>'));
        let Some(inner) = inner else {
            self.problem(at, ProblemKind::MalformedAttribute);
            return None;
        };
        let inner = inner.strip_suffix('/').unwrap_or(inner);
        Some(BytesStart::from_content(inner, element.name_len()))
    }

    fn bind(&mut self, start: &BytesStart<'_>, at: &At) {
        let mut malformed = false;
        for attribute in start.attributes() {
            let Ok(attribute) = attribute else {
                malformed = true;
                continue;
            };
            let key = attribute.key.into_inner().to_owned();
            let prefix = if key == "xmlns" {
                Some(String::new())
            } else {
                key.strip_prefix("xmlns:").map(str::to_owned)
            };
            let Some(prefix) = prefix else { continue };
            match attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0) {
                Ok(uri) => self.scopes.push((prefix, uri.into_owned())),
                Err(_) => malformed = true,
            }
        }
        if malformed {
            self.problem(at, ProblemKind::MalformedAttribute);
        }
    }

    /// Returns the namespace `prefix` is bound to: the empty string for no prefix and no
    /// default namespace.
    fn resolve(&self, prefix: &str) -> Option<String> {
        if prefix == "xml" {
            return Some(XML.to_owned());
        }
        self.scopes
            .iter()
            .rev()
            .find(|(bound, _)| bound == prefix)
            .map(|(_, uri)| uri.clone())
            .or_else(|| prefix.is_empty().then(String::new))
    }

    fn resolve_or_report(&mut self, prefix: &str, at: &At) -> Option<String> {
        let resolved = self.resolve(prefix);
        if resolved.is_none() {
            self.problem(
                at,
                ProblemKind::UnboundPrefix {
                    prefix: prefix.to_owned(),
                },
            );
        }
        resolved
    }

    fn element_namespace(&mut self, element: Element<'_>, at: &At) -> Option<String> {
        let prefix = element
            .name()
            .split_once(':')
            .map_or("", |(prefix, _)| prefix);
        self.resolve_or_report(prefix, at)
    }

    fn attributes(&mut self, start: &BytesStart<'_>, at: &At) -> Attributes {
        let mut attributes = Attributes::default();
        for attribute in start.attributes() {
            let Ok(attribute) = attribute else {
                self.problem(at, ProblemKind::MalformedAttribute);
                continue;
            };
            let key = attribute.key.into_inner().to_owned();
            if key == "xmlns" || key.starts_with("xmlns:") {
                continue;
            }
            let Ok(value) = attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0) else {
                self.problem(at, ProblemKind::MalformedAttribute);
                continue;
            };
            let Some((prefix, local)) = key.split_once(':') else {
                attributes.plain.push((key, value.into_owned()));
                continue;
            };
            let Some(namespace) = self.resolve_or_report(prefix, at) else {
                continue;
            };
            match (namespace == XSI, local) {
                (true, "type") => attributes.xsi_type = self.qualified_name(&value, at),
                (true, "nil") => match boolean(collapse(&value)) {
                    Some(nil) => attributes.nil = nil == "1",
                    None => self.problem(
                        at,
                        ProblemKind::InvalidValue {
                            expected: "xsd:boolean".into(),
                        },
                    ),
                },
                _ => self.problem(at, ProblemKind::UndeclaredAttribute { name: key.clone() }),
            }
        }
        attributes
    }

    fn qualified_name(&mut self, value: &str, at: &At) -> Option<(String, String)> {
        let value = collapse(value);
        let (prefix, local) = value.split_once(':').unwrap_or(("", value));
        let namespace = self.resolve_or_report(prefix, at)?;
        Some((namespace, local.to_owned()))
    }

    /// Reads `element` as `expect`, the field `field` of its parent when it has one.
    fn element(
        &mut self,
        element: Element<'_>,
        expect: Expect,
        field: Option<(&'static TypeDescriptor, &'static str)>,
        at: &At,
    ) -> Option<Node> {
        if at.depth > UNDECLARED_MAX_DEPTH {
            self.problem(at, ProblemKind::TooDeep);
            return None;
        }
        let depth = self.scopes.len();
        let start = self.tag(element, at)?;
        self.bind(&start, at);
        let namespace = self.element_namespace(element, at);
        if namespace.as_ref().is_some_and(|ns| *ns != self.namespace) {
            self.problem(at, ProblemKind::ForeignNamespace);
        }
        let node = self.attributes_then_content(element, &start, expect, field, at);
        self.scopes.truncate(depth);
        node
    }

    fn attributes_then_content(
        &mut self,
        element: Element<'_>,
        start: &BytesStart<'_>,
        expect: Expect,
        field: Option<(&'static TypeDescriptor, &'static str)>,
        at: &At,
    ) -> Option<Node> {
        let attributes = self.attributes(start, at);
        let mut qualifier = String::new();
        let mut expect = expect;
        if let Some((namespace, local)) = &attributes.xsi_type {
            qualifier.push_str("T(");
            quote(&mut qualifier, namespace);
            quote(&mut qualifier, local);
            qualifier.push(')');
            if let Expect::Struct(declared) = expect {
                match self.subtype(declared, namespace, local) {
                    Some(named) => expect = Expect::Struct(named),
                    None => self.problem(at, ProblemKind::UnknownXsiType),
                }
            }
        }
        if attributes.nil {
            let has_content = element
                .children()
                .any(|child| !matches!(child, Child::Other));
            if has_content {
                self.problem(at, ProblemKind::NilWithContent);
            }
            for (name, _) in &attributes.plain {
                self.problem(at, ProblemKind::UndeclaredAttribute { name: name.clone() });
            }
            qualifier.push_str("nil");
            return Some(Node {
                form: Form::of(qualifier),
                fields: BTreeMap::new(),
            });
        }
        match expect {
            Expect::Struct(descriptor) => {
                self.structure(element, descriptor, &attributes, &qualifier, at)
            }
            Expect::Enum(_) | Expect::Scalar(_) => {
                for (name, _) in &attributes.plain {
                    self.problem(at, ProblemKind::UndeclaredAttribute { name: name.clone() });
                }
                let content = self.scalar_text(element, at)?;
                let value = self.scalar(&content, expect, field, at)?;
                Some(Node {
                    form: Form::of(format!("{qualifier}{value}")),
                    fields: BTreeMap::new(),
                })
            }
        }
    }

    /// Returns the type `xsi:type` names, when it is `declared` or a type of the catalog that
    /// extends it, in the namespace of the document.
    fn subtype(
        &self,
        declared: &'static TypeDescriptor,
        namespace: &str,
        local: &str,
    ) -> Option<&'static TypeDescriptor> {
        if namespace != self.namespace {
            return None;
        }
        if declared.salesforce_name() == Some(local) {
            return Some(declared);
        }
        catalog()
            .types_named(local)
            .find(|candidate| candidate.extends(declared))
    }

    /// Returns the character data of an element that holds a scalar.
    fn scalar_text(&mut self, element: Element<'_>, at: &At) -> Option<String> {
        let mut content = String::new();
        let mut whole = true;
        for child in element.children() {
            match child {
                Child::Text(raw) => match decode_text(raw) {
                    Some(text) => content.push_str(&text),
                    None => {
                        self.problem(at, ProblemKind::MalformedText);
                        whole = false;
                    }
                },
                Child::CData(raw) => content.push_str(&super::scalar::end_of_lines(raw)),
                Child::Element(_) => {
                    self.problem(at, ProblemKind::ElementInScalar);
                    whole = false;
                }
                Child::Other => {}
            }
        }
        whole.then_some(content)
    }

    /// Returns the form of the scalar `content` read as `expect`.
    fn scalar(
        &mut self,
        content: &str,
        expect: Expect,
        field: Option<(&'static TypeDescriptor, &'static str)>,
        at: &At,
    ) -> Option<String> {
        let mut out = String::new();
        if let Some(normalizer) =
            field.and_then(|(owner, wire)| self.options.normalizer(owner, wire))
        {
            let tag = normalizer.tag().to_owned();
            let Some(value) = normalizer.normalize(content) else {
                self.problem(at, ProblemKind::NormalizerRefused { tag });
                return None;
            };
            out.push('n');
            quote(&mut out, &tag);
            quote(&mut out, &value);
            return Some(out);
        }
        let invalid = |walk: &mut Self, expected: &str| {
            walk.problem(
                at,
                ProblemKind::InvalidValue {
                    expected: expected.to_owned(),
                },
            );
            None
        };
        let kind = match expect {
            Expect::Enum(descriptor) => {
                if content.is_empty() {
                    return Some("e".into());
                }
                if !descriptor.declared_values().contains(&content) {
                    return invalid(self, descriptor.rust_name());
                }
                out.push('v');
                quote(&mut out, content);
                return Some(out);
            }
            Expect::Scalar(kind) => kind,
            Expect::Struct(_) => return None,
        };
        match kind {
            ScalarKind::String => {
                out.push('s');
                quote(&mut out, content);
            }
            ScalarKind::XsiValue => {
                out.push('x');
                quote(&mut out, content);
            }
            ScalarKind::Boolean
            | ScalarKind::Int
            | ScalarKind::Long
            | ScalarKind::Decimal
            | ScalarKind::Number
            | ScalarKind::TemporalValue => {
                let value = collapse(content);
                if value.is_empty() {
                    return Some("e".into());
                }
                let (tag, normal, expected) = match kind {
                    ScalarKind::Boolean => ('b', boolean(value).map(str::to_owned), "xsd:boolean"),
                    ScalarKind::Int => ('i', integer::<i32>(value), "xsd:int"),
                    ScalarKind::Long => ('i', integer::<i64>(value), "xsd:long"),
                    ScalarKind::TemporalValue => (
                        't',
                        value
                            .parse::<TemporalValue>()
                            .ok()
                            .map(|_| value.to_owned()),
                        "date or time",
                    ),
                    _ => ('d', decimal(value), "xsd:double"),
                };
                let Some(normal) = normal else {
                    return invalid(self, expected);
                };
                out.push(tag);
                if tag == 't' {
                    quote(&mut out, &normal);
                } else {
                    out.push_str(&normal);
                }
            }
        }
        Some(out)
    }

    /// Reads an element of a type with fields.
    fn structure(
        &mut self,
        element: Element<'_>,
        descriptor: &'static TypeDescriptor,
        attributes: &Attributes,
        qualifier: &str,
        at: &At,
    ) -> Option<Node> {
        let mut fields: BTreeMap<String, Form> = BTreeMap::new();
        let mut whole = true;
        for (name, value) in &attributes.plain {
            let declared = descriptor
                .field(&format!("@{name}"))
                .filter(|field| field.is_attribute());
            let Some(declared) = declared else {
                self.problem(at, ProblemKind::UndeclaredAttribute { name: name.clone() });
                whole = false;
                continue;
            };
            let Some(expect) = Expect::of(declared.target()) else {
                self.problem(
                    &at.field(declared.wire_name()),
                    ProblemKind::UnsupportedField,
                );
                whole = false;
                continue;
            };
            let field = Some((descriptor, declared.wire_name()));
            match self.scalar(value, expect, field, &at.field(declared.wire_name())) {
                Some(form) => {
                    fields.insert(declared.wire_name().to_owned(), Form::of(form));
                }
                None => whole = false,
            }
        }
        let mut groups: BTreeMap<&str, Vec<Element<'_>>> = BTreeMap::new();
        for child in element.children() {
            match child {
                Child::Element(child) => {
                    let name = child.name();
                    let local = name.split_once(':').map_or(name, |(_, local)| local);
                    groups.entry(local).or_default().push(child);
                }
                Child::Text(raw) => {
                    let blank = decode_text(raw).is_some_and(|text| text.chars().all(is_xml_space));
                    if !blank {
                        self.problem(at, ProblemKind::MixedContent);
                        whole = false;
                    }
                }
                Child::CData(raw) => {
                    if !raw.chars().all(is_xml_space) {
                        self.problem(at, ProblemKind::MixedContent);
                        whole = false;
                    }
                }
                Child::Other => {}
            }
        }
        for (name, elements) in groups {
            let declared = descriptor.field(name).filter(|field| !field.is_attribute());
            let Some(declared) = declared else {
                self.problem(
                    &at.field(name),
                    ProblemKind::UndeclaredElement {
                        name: name.to_owned(),
                    },
                );
                whole = false;
                continue;
            };
            if self.options.leaves_out(descriptor, declared.wire_name()) {
                continue;
            }
            match self.field(descriptor, declared, &elements, &at.field(name)) {
                Some(form) => {
                    fields.insert(declared.wire_name().to_owned(), form);
                }
                None => whole = false,
            }
        }
        if !whole {
            return None;
        }
        let any_free = fields.values().any(|form| form.free.is_some());
        let write = |free: bool| {
            let mut out = String::from(qualifier);
            out.push('{');
            for (name, form) in &fields {
                quote(&mut out, name);
                out.push('=');
                out.push_str(if free { form.free() } else { &form.ordered });
                out.push(';');
            }
            out.push('}');
            out
        };
        let form = Form {
            ordered: write(false),
            free: any_free.then(|| write(true)),
        };
        Some(Node { form, fields })
    }

    /// Reads the elements of one field, in document order.
    fn field(
        &mut self,
        owner: &'static TypeDescriptor,
        declared: &'static FieldDescriptor,
        elements: &[Element<'_>],
        at: &At,
    ) -> Option<Form> {
        let Some(expect) = Expect::of(declared.target()) else {
            self.problem(at, ProblemKind::UnsupportedField);
            return None;
        };
        let wire = Some((owner, declared.wire_name()));
        match declared.multiplicity() {
            Multiplicity::Map => {
                self.problem(at, ProblemKind::UnsupportedField);
                None
            }
            Multiplicity::One => {
                if elements.len() > 1 {
                    self.problem(at, ProblemKind::Repeated);
                    return None;
                }
                let element = elements.first()?;
                self.element(*element, expect, wire, at)
                    .map(|node| node.form)
            }
            Multiplicity::List => {
                let mut items = Vec::with_capacity(elements.len());
                let mut whole = true;
                for (index, element) in elements.iter().enumerate() {
                    match self.element(*element, expect, wire, &at.item(index)) {
                        Some(node) => items.push(node),
                        None => whole = false,
                    }
                }
                if !whole {
                    return None;
                }
                let semantics = declared
                    .list_semantics()
                    .unwrap_or(ListSemantics::Unclassified);
                self.list(items, semantics, at)
            }
        }
    }

    fn list(&mut self, items: Vec<Node>, semantics: ListSemantics, at: &At) -> Option<Form> {
        let join = |forms: &mut dyn Iterator<Item = &str>| {
            let mut out = String::from("[");
            for form in forms {
                out.push_str(form);
                out.push(',');
            }
            out.push(']');
            out
        };
        match semantics {
            ListSemantics::Set { keys } => {
                let mut keyed = Vec::with_capacity(items.len());
                let mut whole = true;
                for (index, item) in items.into_iter().enumerate() {
                    let mut key = String::new();
                    for name in keys {
                        match item.fields.get(*name) {
                            Some(form) => {
                                quote(&mut key, name);
                                key.push('=');
                                key.push_str(&form.ordered);
                                key.push(';');
                            }
                            None => {
                                self.problem(
                                    &at.item(index),
                                    ProblemKind::MissingKey {
                                        key: (*name).to_owned(),
                                    },
                                );
                                whole = false;
                            }
                        }
                    }
                    keyed.push((key, item.form));
                }
                if !whole {
                    return None;
                }
                keyed.sort_by(|a, b| a.0.cmp(&b.0));
                if keyed.windows(2).any(|pair| pair[0].0 == pair[1].0) {
                    self.problem(at, ProblemKind::DuplicateKey);
                    return None;
                }
                let any_free = keyed.iter().any(|(_, form)| form.free.is_some());
                let ordered = join(&mut keyed.iter().map(|(_, form)| form.ordered.as_str()));
                let free = any_free.then(|| join(&mut keyed.iter().map(|(_, form)| form.free())));
                Some(Form { ordered, free })
            }
            ListSemantics::Ordered => {
                let any_free = items.iter().any(|item| item.form.free.is_some());
                let ordered = join(&mut items.iter().map(|item| item.form.ordered.as_str()));
                let free = any_free.then(|| join(&mut items.iter().map(|item| item.form.free())));
                Some(Form { ordered, free })
            }
            ListSemantics::Unclassified => {
                let ordered = join(&mut items.iter().map(|item| item.form.ordered.as_str()));
                let mut sorted: Vec<&str> = items.iter().map(|item| item.form.free()).collect();
                if items.len() > 1 {
                    let in_order: Vec<&str> = items.iter().map(|item| item.form.free()).collect();
                    sorted.sort_unstable();
                    let record = (
                        super::hash_items(super::CONTEXT_LIST_ITEMS, &in_order),
                        super::hash_items(super::CONTEXT_LIST_ITEMS, &sorted),
                    );
                    self.lists
                        .entry(at.schema.clone())
                        .or_default()
                        .push(record);
                }
                let free = join(&mut sorted.into_iter());
                let free = (free != ordered).then_some(free);
                Some(Form { ordered, free })
            }
        }
    }

    /// Returns the elements of `element` named `name`.
    pub(super) fn children_named<'e>(element: Element<'e>, name: &str) -> Vec<Element<'e>> {
        element
            .children()
            .filter_map(|child| match child {
                Child::Element(child) => {
                    let written = child.name();
                    let local = written.split_once(':').map_or(written, |(_, local)| local);
                    (local == name).then_some(child)
                }
                _ => None,
            })
            .collect()
    }

    /// Reads `element` as the root of a component of the type `descriptor`, inside a parent
    /// whose namespace bindings are in scope.
    pub(super) fn component(
        &mut self,
        element: Element<'_>,
        descriptor: &'static TypeDescriptor,
        at: &At,
    ) -> Option<Form> {
        self.element(element, Expect::Struct(descriptor), None, at)
            .map(|node| node.form)
    }
}
