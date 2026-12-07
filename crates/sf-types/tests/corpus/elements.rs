//! The elements of an XML document, as compared before and after a write.
use std::collections::BTreeMap;

use quick_xml::escape::unescape;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

/// One element of a document.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Element {
    /// The slash-separated local names from the root to this element.
    pub path: String,
    /// The attributes as `(name as written, value)`, sorted. The name keeps its prefix and the
    /// value has its references resolved.
    pub attributes: Vec<(String, String)>,
    /// The text of an element with no child element, exactly as written after entity and
    /// character references are resolved; `None` for an element with a child element, whose
    /// text is indentation.
    pub text: Option<String>,
}

/// Returns every element of `xml` in the order of its start tags, or `None` when the document
/// cannot be read.
///
/// Returns `None` for a reference that is neither one of the five predefined entities nor a
/// character reference.
pub fn elements(xml: &str) -> Option<Vec<Element>> {
    let mut reader = Reader::from_str(xml);
    let mut path: Vec<String> = Vec::new();
    let mut text = String::new();
    // The index in `out` of each open element, and whether it has had a child element.
    let mut open: Vec<(usize, bool)> = Vec::new();
    let mut out: Vec<Element> = Vec::new();
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) => {
                if let Some((_, had_child)) = open.last_mut() {
                    *had_child = true;
                }
                path.push(local_name(&start)?);
                out.push(Element {
                    path: path.join("/"),
                    attributes: attributes(&start)?,
                    text: None,
                });
                open.push((out.len() - 1, false));
                text.clear();
            }
            Event::Empty(start) => {
                if let Some((_, had_child)) = open.last_mut() {
                    *had_child = true;
                }
                path.push(local_name(&start)?);
                out.push(Element {
                    path: path.join("/"),
                    attributes: attributes(&start)?,
                    text: Some(String::new()),
                });
                path.pop();
            }
            Event::Text(t) => text.push_str(&t),
            Event::CData(t) => text.push_str(&t),
            Event::GeneralRef(reference) => {
                if let Some(character) = reference.resolve_char_ref().ok()? {
                    text.push(character);
                } else {
                    text.push(match &*reference {
                        "amp" => '&',
                        "lt" => '<',
                        "gt" => '>',
                        "quot" => '"',
                        "apos" => '\'',
                        _ => return None,
                    });
                }
            }
            Event::End(_) => {
                let (index, had_child) = open.pop()?;
                if !had_child {
                    out.get_mut(index)?.text = Some(std::mem::take(&mut text));
                }
                path.pop();
                text.clear();
            }
            Event::Eof => return Some(out),
            _ => {}
        }
    }
}

/// Returns `elements` as they compare when an element that states `xsi:nil="true"` is taken
/// for no element: without each such element, and without the declaration `xmlns:xsi` of the
/// root when no attribute that is left has the prefix.
///
/// A validate-only deploy to the org the fixtures were retrieved from gives one result for a
/// document with the nil element and for the document without it, so a typed write that
/// leaves the element out writes the same component.
pub fn nil_as_absent(mut elements: Vec<Element>) -> Vec<Element> {
    let nil = |element: &Element| {
        element
            .attributes
            .iter()
            .any(|(name, value)| name == "xsi:nil" && matches!(value.trim(), "true" | "1"))
    };
    elements.retain(|element| !nil(element));
    let uses_xsi = elements
        .iter()
        .flat_map(|element| &element.attributes)
        .any(|(name, _)| name.starts_with("xsi:"));
    if !uses_xsi {
        if let Some(root) = elements.first_mut() {
            root.attributes.retain(|(name, _)| name != "xmlns:xsi");
        }
    }
    elements
}

fn local_name(start: &BytesStart) -> Option<String> {
    Some(start.local_name().into_inner().to_owned())
}

fn attributes(start: &BytesStart) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute.ok()?;
        let name = attribute.key.as_ref().to_owned();
        out.push((name, unescape(&attribute.value).ok()?.into_owned()));
    }
    out.sort();
    Some(out)
}

/// One way a written document differs from its original, without any document text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    /// An element of the original has no counterpart in the written document.
    ElementMissing { path: String },
    /// The written document has an element the original has not.
    ElementAdded { path: String },
    /// An attribute of the original is absent from the written element.
    AttributeLost { path: String, name: String },
    /// The written element has an attribute the original element has not.
    AttributeAdded { path: String, name: String },
    /// An attribute is present in both with different values.
    AttributeChanged { path: String, name: String },
    /// The text of a leaf differs only in its leading or trailing whitespace.
    LeafWhitespaceChanged { path: String },
    /// The text of a leaf differs in more than whitespace, or a leaf became a parent or the
    /// reverse.
    LeafTextChanged { path: String },
}

/// Lists the causes of the difference between two documents, sorted and without repeats.
///
/// Elements are paired by path: those equal on both sides cancel, and the rest pair up in
/// document order.
pub fn causes(before: &[Element], after: &[Element]) -> Vec<Cause> {
    let mut by_path: BTreeMap<&str, (Vec<&Element>, Vec<&Element>)> = BTreeMap::new();
    for element in before {
        by_path.entry(&element.path).or_default().0.push(element);
    }
    for element in after {
        by_path.entry(&element.path).or_default().1.push(element);
    }
    let mut causes = Vec::new();
    for (path, (mut old, mut new)) in by_path {
        old.retain(
            |element| match new.iter().position(|other| other == element) {
                Some(position) => {
                    new.remove(position);
                    false
                }
                None => true,
            },
        );
        let path = path.to_owned();
        for (old, new) in old.iter().zip(&new) {
            pair_causes(&path, old, new, &mut causes);
        }
        for _ in new.len()..old.len() {
            causes.push(Cause::ElementMissing { path: path.clone() });
        }
        for _ in old.len()..new.len() {
            causes.push(Cause::ElementAdded { path: path.clone() });
        }
    }
    causes.sort();
    causes.dedup();
    causes
}

fn pair_causes(path: &str, old: &Element, new: &Element, causes: &mut Vec<Cause>) {
    let value = |element: &'_ Element, name: &str| {
        element
            .attributes
            .iter()
            .find(|(attribute, _)| attribute == name)
            .map(|(_, value)| value.clone())
    };
    for (name, old_value) in &old.attributes {
        let (path, name) = (path.to_owned(), name.clone());
        match value(new, &name) {
            None => causes.push(Cause::AttributeLost { path, name }),
            Some(new_value) if new_value != *old_value => {
                causes.push(Cause::AttributeChanged { path, name });
            }
            Some(_) => {}
        }
    }
    for (name, _) in &new.attributes {
        if value(old, name).is_none() {
            causes.push(Cause::AttributeAdded {
                path: path.to_owned(),
                name: name.clone(),
            });
        }
    }
    if old.text != new.text {
        let path = path.to_owned();
        match (&old.text, &new.text) {
            (Some(old), Some(new)) if old.trim() == new.trim() => {
                causes.push(Cause::LeafWhitespaceChanged { path });
            }
            _ => causes.push(Cause::LeafTextChanged { path }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        elements(a).expect("a is readable") == elements(b).expect("b is readable")
    }

    fn reordered(a: &str, b: &str) -> bool {
        let (mut a, mut b) = (
            elements(a).expect("a is readable"),
            elements(b).expect("b is readable"),
        );
        a.sort();
        b.sort();
        a == b
    }

    fn same_with_nil_as_absent(a: &str, b: &str) -> bool {
        let read = |xml| nil_as_absent(elements(xml).expect("the document is readable"));
        read(a) == read(b)
    }

    #[test]
    fn a_nil_element_is_no_element_and_its_unused_declaration_is_dropped() {
        let nil = r#"<R xmlns:xsi="urn:i"><a xsi:nil="true"/><b>t</b></R>"#;
        assert!(!same(nil, "<R><b>t</b></R>"));
        assert!(same_with_nil_as_absent(nil, "<R><b>t</b></R>"));
    }

    #[test]
    fn an_empty_element_that_is_not_nil_is_still_a_difference() {
        assert!(!same_with_nil_as_absent(
            "<R><a/><b>t</b></R>",
            "<R><b>t</b></R>"
        ));
        let stated_false = r#"<R xmlns:xsi="urn:i"><a xsi:nil="false"/></R>"#;
        assert!(!same_with_nil_as_absent(stated_false, "<R/>"));
    }

    #[test]
    fn the_xsi_declaration_is_kept_while_another_attribute_uses_it() {
        let typed = r#"<R xmlns:xsi="urn:i"><a xsi:nil="true"/><b xsi:type="t">v</b></R>"#;
        assert!(!same_with_nil_as_absent(
            typed,
            r#"<R><b xsi:type="t">v</b></R>"#
        ));
        assert!(same_with_nil_as_absent(
            typed,
            r#"<R xmlns:xsi="urn:i"><b xsi:type="t">v</b></R>"#
        ));
    }

    #[test]
    fn a_dropped_attribute_is_a_difference() {
        let (a, b) = (r#"<R x="1"><a/></R>"#, "<R><a/></R>");
        assert!(!same(a, b));
        let causes = causes(&elements(a).unwrap(), &elements(b).unwrap());
        assert_eq!(
            causes,
            [Cause::AttributeLost {
                path: "R".to_owned(),
                name: "x".to_owned()
            }]
        );
    }

    #[test]
    fn a_dropped_attribute_of_a_leaf_is_a_difference() {
        assert!(!same(r#"<R><a k="1">t</a></R>"#, "<R><a>t</a></R>"));
    }

    #[test]
    fn a_changed_attribute_value_is_a_difference() {
        let (a, b) = (r#"<R x="1"/>"#, r#"<R x="2"/>"#);
        assert!(!same(a, b));
        let causes = causes(&elements(a).unwrap(), &elements(b).unwrap());
        assert_eq!(
            causes,
            [Cause::AttributeChanged {
                path: "R".to_owned(),
                name: "x".to_owned()
            }]
        );
    }

    #[test]
    fn a_changed_attribute_prefix_is_a_difference() {
        assert!(!same(r#"<R xsi:type="t"/>"#, r#"<R type="t"/>"#));
    }

    #[test]
    fn reordered_attributes_are_not_a_difference() {
        assert!(same(r#"<R a="1" b="2"/>"#, r#"<R b="2" a="1"/>"#));
    }

    #[test]
    fn a_character_reference_equals_the_literal_character() {
        assert!(same("<R><a>&#169;</a></R>", "<R><a>\u{a9}</a></R>"));
        assert!(same("<R><a>&#xA9;</a></R>", "<R><a>\u{a9}</a></R>"));
        assert!(same("<R><a>&amp;</a></R>", "<R><a>&#38;</a></R>"));
    }

    #[test]
    fn different_character_references_are_a_difference() {
        assert!(!same("<R><a>&#169;</a></R>", "<R><a>&#10;</a></R>"));
        assert!(!same("<R><a>&#169;</a></R>", "<R><a>?</a></R>"));
    }

    #[test]
    fn an_unknown_entity_is_unreadable() {
        assert!(elements("<R><a>&nbsp;</a></R>").is_none());
    }

    #[test]
    fn a_leaf_gaining_or_losing_whitespace_is_a_difference() {
        let (a, b) = ("<R><a>t</a></R>", "<R><a> t</a></R>");
        assert!(!same(a, b));
        assert!(!same(b, a));
        assert!(!same("<R><a>t</a></R>", "<R><a>t\n</a></R>"));
        let causes = causes(&elements(a).unwrap(), &elements(b).unwrap());
        assert_eq!(
            causes,
            [Cause::LeafWhitespaceChanged {
                path: "R/a".to_owned()
            }]
        );
    }

    #[test]
    fn indentation_between_elements_is_not_a_difference() {
        assert!(same(
            "<R><a>1</a><b><c>2</c></b></R>",
            "<R>\n    <a>1</a>\n    <b>\n        <c>2</c>\n    </b>\n</R>\n"
        ));
    }

    #[test]
    fn the_order_of_elements_is_a_reordering_not_a_difference_of_content() {
        let (a, b) = ("<R><a>1</a><b>2</b></R>", "<R><b>2</b><a>1</a></R>");
        assert!(!same(a, b));
        assert!(reordered(a, b));
    }

    #[test]
    fn a_changed_leaf_text_is_a_difference() {
        assert!(!same("<R><a>1</a></R>", "<R><a>2</a></R>"));
        assert!(!reordered("<R><a>1</a></R>", "<R><a>2</a></R>"));
    }
}
