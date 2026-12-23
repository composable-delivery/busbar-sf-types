//! `from_metadata_xml` and `to_metadata_xml` against hand-written metadata types: the limits,
//! the root element, the elements the type does not declare and the attributes of the root.

use busbar_sf_types::component::{MetadataType, XsiNamespaces};
use busbar_sf_types::descriptor::{
    Described, FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind, TypeDescriptor,
    TypeKind, TypeRef, UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN,
};
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use serde::{Deserialize, Serialize};

/// A type whose every field is optional, so a document of any other type reads as one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Widget {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

static WIDGET_FIELDS: [FieldDescriptor; 1] = [FieldDescriptor::new(
    "name",
    "name",
    Presence::Optional,
    Multiplicity::One,
    FieldTarget::Scalar(ScalarKind::String),
)];
static WIDGET_DESCRIPTOR: TypeDescriptor = TypeDescriptor::new(
    "Widget",
    Some("Widget"),
    TypeKind::MetadataComponent,
    "tests::widget",
    "widget",
)
.with_fields(&WIDGET_FIELDS);

impl Described for Widget {
    const DESCRIPTOR: &'static TypeDescriptor = &WIDGET_DESCRIPTOR;
}

impl MetadataType for Widget {
    const METADATA_TYPE_NAME: &'static str = "Widget";

    fn api_name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}

/// A type whose serializer writes an attribute on the root element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Gadget {
    #[serde(rename = "@kind")]
    kind: String,
    name: String,
}

static GADGET_FIELDS: [FieldDescriptor; 2] = [
    FieldDescriptor::new(
        "kind",
        "@kind",
        Presence::Required,
        Multiplicity::One,
        FieldTarget::Scalar(ScalarKind::String),
    ),
    FieldDescriptor::new(
        "name",
        "name",
        Presence::Required,
        Multiplicity::One,
        FieldTarget::Scalar(ScalarKind::String),
    ),
];
static GADGET_DESCRIPTOR: TypeDescriptor = TypeDescriptor::new(
    "Gadget",
    Some("Gadget"),
    TypeKind::MetadataComponent,
    "tests::gadget",
    "gadget",
)
.with_fields(&GADGET_FIELDS);

impl Described for Gadget {
    const DESCRIPTOR: &'static TypeDescriptor = &GADGET_DESCRIPTOR;
}

impl MetadataType for Gadget {
    const METADATA_TYPE_NAME: &'static str = "Gadget";

    fn api_name(&self) -> Option<&str> {
        Some(&self.name)
    }
}

/// A `WhenUsedNested` document whose root holds `depth - 1` elements `x` nested in one another,
/// so `depth` elements are open at the deepest point. The type declares every one of them.
fn nested_document(depth: usize) -> String {
    format!(
        "<WhenUsedNested>{}{}</WhenUsedNested>",
        "<x>".repeat(depth - 1),
        "</x>".repeat(depth - 1)
    )
}

fn is_deserialize_error<T: std::fmt::Debug>(result: Result<T, XmlError>) -> bool {
    matches!(result, Err(XmlError::Deserialize(_)))
}

/// The text of the cause of `error`, which holds what the message of `error` does not.
fn cause(error: &XmlError) -> String {
    std::error::Error::source(error)
        .expect("an XmlError has a cause")
        .to_string()
}

/// The paths of the undeclared elements a read was refused for.
fn undeclared_paths<T: std::fmt::Debug>(result: Result<T, XmlError>) -> Vec<String> {
    match result {
        Err(XmlError::Undeclared(elements)) => elements
            .iter()
            .map(|element| element.path().to_owned())
            .collect(),
        other => panic!("not refused for undeclared elements: {other:?}"),
    }
}

#[test]
fn from_metadata_xml_reads_a_document_at_the_depth_limit_and_refuses_one_deeper() {
    let at_limit = WhenUsedNested::from_metadata_xml(&nested_document(UNDECLARED_MAX_DEPTH));
    assert_eq!(
        at_limit.expect("the depth limit is not exceeded"),
        WhenUsedNested::nested(UNDECLARED_MAX_DEPTH)
    );
    let error = WhenUsedNested::from_metadata_xml(&nested_document(UNDECLARED_MAX_DEPTH + 1))
        .expect_err("one level too deep");
    assert!(cause(&error).contains("128"), "{error}");
}

#[test]
fn from_metadata_xml_refuses_an_undeclared_element_and_lists_it() {
    assert_eq!(
        undeclared_paths(Widget::from_metadata_xml(
            "<Widget><name>n</name><colour>red</colour></Widget>"
        )),
        ["Widget/colour"]
    );
    let error = Widget::from_metadata_xml("<Widget><colour>s3cret</colour></Widget>")
        .expect_err("an undeclared element");
    assert_eq!(
        error.to_string(),
        "the document holds elements or attributes the type does not declare: Widget/colour"
    );
    assert!(std::error::Error::source(&error).is_none());
    assert!(!format!("{error:?}").contains("s3cret"), "{error:?}");
}

/// An element whose name is at the limit is refused because the type does not declare it, and
/// one whose name is a byte longer because of its name.
#[test]
fn from_metadata_xml_refuses_an_over_long_name_without_quoting_it() {
    let at_limit = "n".repeat(UNDECLARED_MAX_NAME_LEN);
    assert_eq!(
        undeclared_paths(Widget::from_metadata_xml(&format!(
            "<Widget><{at_limit}/></Widget>"
        ))),
        [format!("Widget/{at_limit}")]
    );

    let long = "n".repeat(UNDECLARED_MAX_NAME_LEN + 1);
    let error = Widget::from_metadata_xml(&format!("<Widget><{long}/></Widget>"))
        .expect_err("a name one byte too long");
    assert!(cause(&error).contains("255"), "{error}");
    assert!(!cause(&error).contains(&long));
    assert!(!error.to_string().contains(&long));
}

#[test]
fn from_metadata_xml_refuses_a_document_longer_than_the_size_limit() {
    let padding = " ".repeat(32 * 1024 * 1024 - "<Widget/>".len());
    let at_limit = format!("<Widget/>{padding}");
    assert_eq!(at_limit.len(), 32 * 1024 * 1024);
    assert!(Widget::from_metadata_xml(&at_limit).is_ok());
    assert!(is_deserialize_error(Widget::from_metadata_xml(&format!(
        "{at_limit} "
    ))));
}

/// A root element of another name is the one undeclared element: nothing below it is checked,
/// and nothing of its content is in the message.
#[test]
fn from_metadata_xml_refuses_a_document_of_another_type() {
    assert_eq!(
        undeclared_paths(Widget::from_metadata_xml(
            "<Other><name>n</name><colour>red</colour></Other>"
        )),
        ["Other"]
    );
    let error = Widget::from_metadata_xml("<Other><name>s3cret</name></Other>")
        .expect_err("the root is another type's");
    assert_eq!(
        error.to_string(),
        "the document holds elements or attributes the type does not declare: Other"
    );
    assert!(!format!("{error:?}").contains("s3cret"), "{error:?}");
}

#[test]
fn from_metadata_xml_reads_the_root_by_its_local_name() {
    let widget =
        Widget::from_metadata_xml("<md:Widget xmlns:md=\"urn:x\"/>").expect("a prefixed root");
    assert_eq!(widget.name, None);
}

#[test]
fn from_metadata_xml_refuses_an_element_after_the_root() {
    assert!(is_deserialize_error(Widget::from_metadata_xml(
        "<Widget/><Widget/>"
    )));
    assert!(is_deserialize_error(Widget::from_metadata_xml(
        "<Widget><name>a</name></Widget><name>b</name>"
    )));
}

#[test]
fn from_metadata_xml_accepts_whitespace_comments_and_instructions_after_the_root() {
    let xml =
        "<?xml version=\"1.0\"?>\n<Widget><name>n</name></Widget>\n<!-- end -->\n<?tail x?>\n";
    assert_eq!(
        Widget::from_metadata_xml(xml).expect("a trailing comment"),
        Widget {
            name: Some("n".to_owned())
        }
    );
}

#[test]
fn from_metadata_xml_refuses_text_after_the_root() {
    assert!(is_deserialize_error(Widget::from_metadata_xml(
        "<Widget/>trailing"
    )));
}

#[test]
fn to_metadata_xml_keeps_an_attribute_the_serializer_wrote_on_the_root() {
    let gadget = Gadget {
        kind: "k".to_owned(),
        name: "n".to_owned(),
    };
    let xml = gadget.to_metadata_xml().expect("serializes");
    assert!(xml.contains("kind=\"k\""), "{xml}");
    assert!(
        xml.contains("xmlns=\"http://soap.sforce.com/2006/04/metadata\""),
        "{xml}"
    );
    assert_eq!(Gadget::from_metadata_xml(&xml).expect("reads back"), gadget);
}

/// A type of elements nested in one another, whose type declares its namespaces when they are
/// used.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct WhenUsedNested {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    x: Option<Box<WhenUsedNested>>,
}

static NESTED_FIELDS: [FieldDescriptor; 1] = [FieldDescriptor::new(
    "x",
    "x",
    Presence::Optional,
    Multiplicity::One,
    FieldTarget::Type(TypeRef::new(&NESTED_DESCRIPTOR)),
)];
static NESTED_DESCRIPTOR: TypeDescriptor = TypeDescriptor::new(
    "WhenUsedNested",
    Some("WhenUsedNested"),
    TypeKind::MetadataComponent,
    "tests::nested",
    "nested",
)
.with_fields(&NESTED_FIELDS);

impl Described for WhenUsedNested {
    const DESCRIPTOR: &'static TypeDescriptor = &NESTED_DESCRIPTOR;
}

impl MetadataType for WhenUsedNested {
    const METADATA_TYPE_NAME: &'static str = "WhenUsedNested";
    const XSI_NAMESPACES: XsiNamespaces = XsiNamespaces::WhenUsed;

    fn api_name(&self) -> Option<&str> {
        None
    }
}

impl WhenUsedNested {
    fn nested(depth: usize) -> Self {
        (1..depth).fold(Self { x: None }, |inner, _| Self {
            x: Some(Box::new(inner)),
        })
    }
}

#[test]
fn a_value_deeper_than_a_document_may_be_is_serialized_by_a_type_that_declares_namespaces_when_used(
) {
    // Only a type that declares its namespaces when they are used scans the text the
    // serializer wrote, to find which it uses. The text is deeper than a document that is read
    // is allowed to be, and the scan does not refuse it.
    let depth = UNDECLARED_MAX_DEPTH + 2;
    let written = WhenUsedNested::nested(depth)
        .to_metadata_xml()
        .expect("a value deeper than the limit of a read document serializes");
    assert!(
        written.starts_with(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<WhenUsedNested xmlns=\"http://soap.sforce.com/2006/04/metadata\"><x>"
        ),
        "{}",
        &written[..written.len().min(200)]
    );
    assert_eq!(written.matches("<x").count(), depth - 1);
}

#[test]
fn to_metadata_xml_declares_the_namespace_on_an_empty_root() {
    let xml = Widget { name: None }.to_metadata_xml().expect("serializes");
    assert_eq!(
        xml,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Widget xmlns=\"http://soap.sforce.com/2006/04/metadata\"/>"
    );
}
