//! Tests of the merge on documents of any shape: `update_with` takes the three texts, so each
//! test states `old`, `base` and `new` and the exact text that results.

use super::{Document, UpdateError};

/// Merges the difference between `base` and `new` into `old`, checks that the result equals
/// the document parsed from its own text, and returns its text.
fn merged(old: &str, base: &str, new: &str) -> String {
    let mut document = Document::parse(old).expect("old parses");
    document
        .update_with(base, new, |_| Some(new.to_owned()))
        .expect("the merge is accepted");
    assert_eq!(
        document,
        Document::parse(&document.to_xml()).expect("the result parses"),
        "a merged document equals the document parsed from its text"
    );
    document.to_xml()
}

#[test]
fn a_leaf_that_gets_children_keeps_the_children_the_struct_does_not_declare() {
    let written = merged(
        "<r>\n  <o>\n    <u>keep</u>\n  </o>\n</r>",
        "<r><o/></r>",
        "<r><o><x>1</x></o></r>",
    );
    assert_eq!(
        written,
        "<r>\n  <o>\n    <x>1</x>\n    <u>keep</u>\n  </o>\n</r>"
    );
}

#[test]
fn an_element_that_loses_its_children_keeps_the_children_the_struct_does_not_declare() {
    let written = merged(
        "<r>\n  <o>\n    <x>1</x>\n    <u>keep</u>\n  </o>\n</r>",
        "<r><o><x>1</x></o></r>",
        "<r><o/></r>",
    );
    assert_eq!(written, "<r>\n  <o>\n    <u>keep</u>\n  </o>\n</r>");
}

#[test]
fn a_leaf_that_holds_a_comment_keeps_it_when_it_gets_children() {
    let written = merged(
        "<r>\n  <o><!-- c --></o>\n</r>",
        "<r><o/></r>",
        "<r><o><x>1</x></o></r>",
    );
    assert_eq!(written, "<r>\n  <o><!-- c --><x>1</x></o>\n</r>");
}

#[test]
fn a_leaf_with_no_element_and_no_comment_is_replaced_whole() {
    let written = merged(
        "<r>\n  <o>text</o>\n</r>",
        "<r><o>text</o></r>",
        "<r><o><x>1</x></o></r>",
    );
    assert_eq!(written, "<r>\n  <o>\n    <x>1</x>\n  </o>\n</r>");
}

#[test]
fn a_replaced_compound_element_after_irregular_indentation_uses_four_spaces() {
    // Five spaces are not a whole number of units at depth 2.
    assert_eq!(
        merged(
            "<r>\n    <o>\n     <p>text</p>\n    </o>\n</r>",
            "<r><o><p>text</p></o></r>",
            "<r><o><p><x>1</x></p></o></r>"
        ),
        "<r>\n    <o>\n     <p>\n            <x>1</x>\n        </p>\n    </o>\n</r>"
    );
    assert_eq!(
        merged(
            "<r><o><p>text</p></o></r>",
            "<r><o><p>text</p></o></r>",
            "<r><o><p><x>1</x></p></o></r>"
        ),
        "<r><o><p><x>1</x></p></o></r>"
    );
}

#[test]
fn text_nodes_that_a_removal_leaves_side_by_side_are_one_node() {
    assert_eq!(
        merged("<r>x<a/>\n</r>", "<r><a/></r>", "<r/>"),
        "<r>x\n</r>"
    );
}

#[test]
fn an_insertion_into_a_parent_with_only_a_comment_goes_after_the_comment() {
    let written = merged(
        "<r xmlns=\"u\">\n  <!-- c -->\n</r>\n",
        "<r xmlns=\"u\"/>",
        "<r xmlns=\"u\"><a>1</a></r>",
    );
    assert_eq!(written, "<r xmlns=\"u\">\n  <!-- c -->\n  <a>1</a>\n</r>\n");
}

#[test]
fn an_imported_item_is_indented_in_the_style_of_the_document() {
    let base = "<r><p><q>1</q></p></r>";
    let new = "<r><p><q>1</q></p><p><q>2</q><s><t>3</t></s></p></r>";
    for (newline, unit) in [("\n", "  "), ("\n", "\t"), ("\r\n", "    ")] {
        let old = format!(
            "<r>{newline}{unit}<p>{newline}{unit}{unit}<q>1</q>{newline}{unit}</p>{newline}</r>"
        );
        let written = merged(&old, base, new);
        let (n, u) = (newline, unit);
        assert_eq!(
            written,
            format!(
                "<r>{n}{u}<p>{n}{u}{u}<q>1</q>{n}{u}</p>{n}{u}<p>{n}{u}{u}<q>2</q>{n}{u}{u}<s>{n}{u}{u}{u}<t>3</t>{n}{u}{u}</s>{n}{u}</p>{n}</r>"
            ),
            "{newline:?} {unit:?}"
        );
    }
}

#[test]
fn an_imported_item_is_indented_one_level_per_depth() {
    let written = merged(
        "<r>\n  <p>\n    <q>1</q>\n  </p>\n</r>",
        "<r><p><q>1</q></p></r>",
        "<r><p><q>1</q><s><t>3</t></s></p></r>",
    );
    assert_eq!(
        written,
        "<r>\n  <p>\n    <q>1</q>\n    <s>\n      <t>3</t>\n    </s>\n  </p>\n</r>"
    );
}

#[test]
fn a_comment_above_a_removed_element_is_kept() {
    let written = merged(
        "<r>\n  <!-- about a -->\n  <a>1</a>\n  <b>2</b>\n</r>",
        "<r><a>1</a><b>2</b></r>",
        "<r><b>2</b></r>",
    );
    assert_eq!(written, "<r>\n  <!-- about a -->\n  <b>2</b>\n</r>");
}

#[test]
fn xsi_type_is_recognised_by_its_namespace_whatever_the_prefix() {
    const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
    const XSD: &str = "http://www.w3.org/2001/XMLSchema";
    let old = format!("<r xmlns:x=\"{XSI}\">\n  <v>1</v>\n</r>");
    let base = format!("<r xmlns:x=\"{XSI}\"><v>1</v></r>");
    let new = format!("<r xmlns:x=\"{XSI}\" xmlns:xsd=\"{XSD}\"><v x:type=\"xsd:int\">1</v></r>");
    assert_eq!(
        merged(&old, &base, &new),
        format!("<r xmlns:x=\"{XSI}\" xmlns:xsd=\"{XSD}\">\n  <v x:type=\"xsd:int\">1</v>\n</r>")
    );
}

#[test]
fn an_element_inserted_under_a_prefixed_root_takes_its_prefix() {
    let written = merged(
        "<md:R xmlns:md=\"u\">\n  <md:a>1</md:a>\n</md:R>",
        "<R xmlns=\"u\"><a>1</a></R>",
        "<R xmlns=\"u\"><a>1</a><b><c>2</c></b></R>",
    );
    assert_eq!(
        written,
        "<md:R xmlns:md=\"u\">\n  <md:a>1</md:a>\n  <md:b>\n    <md:c>2</md:c>\n  </md:b>\n</md:R>"
    );
}

#[test]
fn a_result_that_does_not_read_back_as_the_value_is_refused_and_the_document_is_unchanged() {
    let xml = "<r>\n  <a>1</a>\n</r>";
    for reread in [None, Some("<r><a>3</a></r>".to_owned())] {
        let mut document = Document::parse(xml).expect("parses");
        let error = document
            .update_with("<r><a>1</a></r>", "<r><a>2</a></r>", |_| reread)
            .expect_err("the result does not read back");
        assert!(matches!(error, UpdateError::NotApplied), "{error:?}");
        assert!(!error.to_string().contains('1'), "{error}");
        assert_eq!(document.to_xml(), xml);
    }
}

#[test]
fn a_text_that_is_not_a_document_is_refused_and_the_document_is_unchanged() {
    let xml = "<r><a>1</a></r>";
    let mut document = Document::parse(xml).expect("parses");
    let error = document
        .update_with(xml, "<r><a>", |_| None)
        .expect_err("not a document");
    assert!(matches!(error, UpdateError::Serialized(_)), "{error:?}");
    assert_eq!(document.to_xml(), xml);
}

#[test]
fn an_element_that_loses_text_and_gets_children_loses_the_text_and_keeps_the_comment() {
    let written = merged(
        "<r>\n  <o>old<!-- c --></o>\n</r>",
        "<r><o>old</o></r>",
        "<r><o><x>1</x></o></r>",
    );
    assert_eq!(written, "<r>\n  <o><!-- c --><x>1</x></o>\n</r>");
}

#[test]
fn an_insertion_into_a_parent_with_only_whitespace_is_laid_out_on_lines() {
    assert_eq!(
        merged("<r>\n</r>", "<r/>", "<r><a>1</a></r>"),
        "<r>\n    <a>1</a>\n</r>"
    );
    assert_eq!(
        merged(
            "<r>\n    <o>\n    </o>\n</r>",
            "<r><o/></r>",
            "<r><o><a><b>1</b></a></o></r>"
        ),
        "<r>\n    <o>\n        <a>\n            <b>1</b>\n        </a>\n    </o>\n</r>"
    );
}

#[test]
fn an_insertion_into_an_empty_element_of_a_multi_line_document_is_laid_out_on_lines() {
    assert_eq!(
        merged(
            "<r>\n    <o/>\n</r>",
            "<r><o/></r>",
            "<r><o><a>1</a></o></r>"
        ),
        "<r>\n    <o>\n        <a>1</a>\n    </o>\n</r>"
    );
}

#[test]
fn an_insertion_after_a_neighbour_with_irregular_indentation_uses_four_spaces() {
    // Five spaces are not a whole number of units at depth 2.
    assert_eq!(
        merged(
            "<r>\n    <o>\n     <x>1</x>\n    </o>\n</r>",
            "<r><o><x>1</x></o></r>",
            "<r><o><x>1</x><y><z>2</z></y></o></r>"
        ),
        "<r>\n    <o>\n     <x>1</x>\n        <y>\n            <z>2</z>\n        </y>\n    </o>\n</r>"
    );
}

#[test]
fn an_insertion_into_a_document_on_one_line_stays_compact() {
    assert_eq!(
        merged("<r></r>", "<r/>", "<r><a><b>1</b></a></r>"),
        "<r><a><b>1</b></a></r>"
    );
    assert_eq!(
        merged("<r> </r>", "<r/>", "<r><a>1</a></r>"),
        "<r><a>1</a> </r>"
    );
}

#[test]
fn a_laid_out_insertion_uses_the_line_ending_of_the_document() {
    assert_eq!(
        merged("<r>\r\n</r>", "<r/>", "<r><a>1</a></r>"),
        "<r>\r\n    <a>1</a>\r\n</r>"
    );
    assert_eq!(
        merged(
            "<r>\r\n    <o></o>\r\n</r>",
            "<r><o/></r>",
            "<r><o><a>1</a></o></r>"
        ),
        "<r>\r\n    <o>\r\n        <a>1</a>\r\n    </o>\r\n</r>"
    );
}

#[test]
fn a_document_nested_to_the_limit_is_merged_without_recursion() {
    // The root, the nested elements and `v` are open at once: the most the limit allows.
    let depth = super::Limits::DEFAULT.max_depth() - 2;
    let nest = |inner: &str| {
        let open: String = (0..depth).map(|i| format!("<e{i}>")).collect();
        let close: String = (0..depth).rev().map(|i| format!("</e{i}>")).collect();
        format!("<r>{open}{inner}{close}</r>")
    };
    let written = merged(&nest("<v>1</v>"), &nest("<v>1</v>"), &nest("<v>2</v>"));
    assert_eq!(written, nest("<v>2</v>"));
}
