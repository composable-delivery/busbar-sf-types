//! Tests of the merge on documents of any shape: `update_with` takes the three texts, so each
//! test states `old`, `base` and `new` and the exact text that results.

use super::node::{Kind, NodeId};
use super::{Document, DocumentError, Limits, UpdateError};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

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
        assert!(matches!(error, UpdateError::NotApplied { .. }), "{error:?}");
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
fn text_added_to_an_element_with_an_undeclared_child_and_trailing_whitespace_follows_the_child() {
    for (old, expected) in [
        ("<r><v><u/>\n</v></r>", "<r><v><u/>new</v></r>"),
        ("<r><v>\n  <u/>\n</v></r>", "<r><v>\n  <u/>new</v></r>"),
    ] {
        let written = merged(old, "<r><v></v></r>", "<r><v>new</v></r>");
        assert_eq!(written, expected, "{old}");
    }
}

#[test]
fn text_changed_in_an_element_with_an_undeclared_child_and_whitespace_follows_the_child() {
    for (old, expected) in [
        ("<r><v><u/>old\n</v></r>", "<r><v><u/>new</v></r>"),
        ("<r><v>old<u/>\n</v></r>", "<r><v><u/>new</v></r>"),
    ] {
        let written = merged(old, "<r><v>old</v></r>", "<r><v>new</v></r>");
        assert_eq!(written, expected, "{old}");
    }
}

#[test]
fn text_removed_from_an_element_with_an_undeclared_child_and_whitespace_leaves_the_child() {
    for (old, expected) in [
        ("<r><v><u/>old\n</v></r>", "<r><v><u/></v></r>"),
        ("<r><v>\n  <u/>old\n</v></r>", "<r><v>\n  <u/></v></r>"),
        ("<r><v>\n  <u/>\n  old\n</v></r>", "<r><v>\n  <u/></v></r>"),
    ] {
        let written = merged(old, "<r><v>old</v></r>", "<r><v></v></r>");
        assert_eq!(written, expected, "{old}");
    }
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
    // A recursive merge needs a stack frame for every level, so a document this deep overflows
    // a 64 KiB stack long before its innermost element. The root, the nested elements and `v`
    // are open at once: the most the raised limit allows.
    const DEPTH: usize = 5_000;
    let limits = Limits::DEFAULT.with_max_depth(DEPTH + 2);
    let nest = |inner: &str| {
        format!(
            "<r>{}{inner}{}</r>",
            "<e>".repeat(DEPTH),
            "</e>".repeat(DEPTH)
        )
    };
    let (old, base, new) = (nest("<v>1</v>"), nest("<v>1</v>"), nest("<v>2</v>"));
    let expected = new.clone();
    let written = std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(move || {
            let mut document = Document::parse_within(&old, &limits).expect("old parses");
            document
                .update_with(&base, &new, |_| Some(new.clone()))
                .expect("the merge is accepted");
            document.to_xml()
        })
        .expect("a thread starts")
        .join()
        .expect("the merge did not overflow the stack");
    assert_eq!(written, expected);
}

/// The error of an update that `reread` lets through, which must be refused, and the check
/// that the document is unchanged.
fn refused(old: &str, base: &str, new: &str) -> UpdateError {
    let mut document = Document::parse(old).expect("old parses");
    let error = document
        .update_with(base, new, |_| Some(new.to_owned()))
        .expect_err("the update is refused");
    assert_eq!(
        document.to_xml(),
        old,
        "a refused update leaves the document unchanged"
    );
    error
}

const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const XSD: &str = "http://www.w3.org/2001/XMLSchema";

#[test]
fn an_insertion_after_a_long_run_of_blank_lines_does_not_copy_the_run() {
    let old = format!("<r>{}  <a>1</a>\n</r>", "\n".repeat(200_000));
    let new = format!("<r><a>1</a>{}</r>", "<a>1</a>".repeat(100));
    let written = merged(&old, "<r><a>1</a></r>", &new);
    assert!(
        written.len() < old.len() + new.len() + 100 * 64,
        "{} bytes",
        written.len()
    );
    assert_eq!(written.matches("<a>1</a>").count(), 101);
}

#[test]
fn an_insertion_into_a_document_with_a_very_wide_unit_does_not_replicate_it() {
    let unit = " ".repeat(4096);
    let old = format!("<r>\n{unit}<p>\n{unit}{unit}<q>1</q>\n{unit}</p>\n</r>");
    let deep = format!("{}<t>3</t>{}", "<s>".repeat(8), "</s>".repeat(8));
    let new = format!("<r><p><q>1</q></p><p><q>2</q>{deep}</p></r>");
    let written = merged(&old, "<r><p><q>1</q></p></r>", &new);
    let inserted_elements = 11;
    assert!(
        written.len() < old.len() + new.len() + inserted_elements * 128,
        "{} bytes",
        written.len()
    );
    assert!(
        written.contains("\n    <p>\n        <q>2</q>\n        <s>"),
        "{}",
        &written[written.len() - 200..]
    );
}

#[test]
fn a_result_that_passes_a_limit_is_refused_and_the_document_is_unchanged() {
    let nodes_old = "<r><!-- c --><a>1</a></r>";
    let attributes_new = format!("<r xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">");
    let cases: Vec<(&str, Limits, String, String, String, DocumentError)> = vec![
        (
            "nodes",
            Limits::DEFAULT.with_max_nodes(4),
            nodes_old.to_owned(),
            "<r><a>1</a></r>".to_owned(),
            "<r><a>1</a><b/></r>".to_owned(),
            DocumentError::TooManyNodes { limit: 4 },
        ),
        (
            "input bytes",
            Limits::DEFAULT.with_max_input_bytes(nodes_old.len()),
            nodes_old.to_owned(),
            "<r><a>1</a></r>".to_owned(),
            "<r><a>12</a></r>".to_owned(),
            DocumentError::InputTooLarge {
                limit: nodes_old.len(),
            },
        ),
        (
            "name length",
            Limits::DEFAULT.with_max_name_len(8),
            "<md:r xmlns:md=\"u\"><md:a>1</md:a></md:r>".to_owned(),
            "<r xmlns=\"u\"><a>1</a></r>".to_owned(),
            "<r xmlns=\"u\"><a>1</a><bcdefg>2</bcdefg></r>".to_owned(),
            DocumentError::NameTooLong { limit: 8 },
        ),
        (
            "attributes",
            Limits::DEFAULT.with_max_attributes(2),
            "<r k=\"1\" j=\"2\">\n  <v>1</v>\n</r>".to_owned(),
            format!("{attributes_new}<v>1</v></r>"),
            format!("{attributes_new}<v xsi:type=\"xsd:int\">1</v></r>"),
            DocumentError::TooManyAttributes { limit: 2 },
        ),
    ];
    for (name, limits, old, base, new, expected) in cases {
        let mut document = Document::parse_within(&old, &limits).expect("old is within the limits");
        let error = document
            .update_with(&base, &new, |_| Some(new.clone()))
            .expect_err(name);
        assert!(
            matches!(&error, UpdateError::ExceedsLimits(found) if *found == expected),
            "{name}: {error:?}"
        );
        assert_eq!(document.to_xml(), old, "{name}");
    }
}

#[test]
fn a_result_that_is_nested_deeper_than_the_limits_is_refused() {
    // The depth of a result is the depth of `old` or of `new`, so only a document that is
    // deeper than its own limits is refused for it.
    let old = "<r><a><b><c/></b></a><x>1</x></r>";
    let mut document = Document::parse(old).expect("old parses");
    document.limits = Limits::DEFAULT.with_max_depth(3);
    let error = document
        .update_with("<r><x>1</x></r>", "<r><x>2</x></r>", |_| {
            Some("<r><x>2</x></r>".to_owned())
        })
        .expect_err("too deep");
    assert!(
        matches!(
            &error,
            UpdateError::ExceedsLimits(DocumentError::TooDeep { limit: 3 })
        ),
        "{error:?}"
    );
    assert_eq!(document.to_xml(), old);
}

#[test]
fn a_result_exactly_at_the_limits_is_accepted() {
    let mut document = Document::parse_within(
        "<r><!-- c --><a>1</a></r>",
        &Limits::DEFAULT.with_max_nodes(5),
    )
    .expect("parses");
    document
        .update_with("<r><a>1</a></r>", "<r><a>1</a><b/></r>", |_| {
            Some("<r><a>1</a><b/></r>".to_owned())
        })
        .expect("five nodes are within five");
    assert_eq!(document.to_xml(), "<r><!-- c --><a>1</a><b/></r>");
    assert_eq!(document.limits().max_nodes(), 5);
}

#[test]
fn an_attribute_of_old_that_base_lacks_is_kept_on_every_path() {
    assert_eq!(
        merged(
            "<r>\n  <o u=\"1\"/>\n</r>",
            "<r><o/></r>",
            "<r><o><x>1</x></o></r>"
        ),
        "<r>\n  <o u=\"1\">\n    <x>1</x>\n  </o>\n</r>",
        "replaced"
    );
    assert_eq!(
        merged(
            "<r>\n  <o u=\"1\">\n    <p>1</p>\n  </o>\n</r>",
            "<r><o><p>1</p></o></r>",
            "<r><o><p>2</p></o></r>"
        ),
        "<r>\n  <o u=\"1\">\n    <p>2</p>\n  </o>\n</r>",
        "merged in place"
    );
    assert_eq!(
        merged(
            "<r>\n  <o u=\"1\">a</o>\n</r>",
            "<r><o>a</o></r>",
            "<r><o>b</o></r>"
        ),
        "<r>\n  <o u=\"1\">b</o>\n</r>",
        "retexted"
    );
}

/// Merges with `after_merge` run on the merged copy, with the document's own check of the
/// result and a `reread` that always agrees.
fn damaged(after_merge: impl FnOnce(&mut Document)) -> Result<String, UpdateError> {
    let old = "<r>\n  <!-- c -->\n  <?pi x?>\n  <u a=\"1\"><v/></u>\n  <a>1</a>\n</r>";
    let (base, new) = ("<r><a>1</a></r>", "<r><a>2</a></r>");
    let mut document = Document::parse(old).expect("old parses");
    let outcome = document.update_using(
        base,
        new,
        |_| Some(new.to_owned()),
        |_| None,
        &RandomState::new(),
        after_merge,
    );
    match outcome {
        Ok(()) => Ok(document.to_xml()),
        Err(error) => {
            assert_eq!(
                document.to_xml(),
                old,
                "a refused update leaves the document unchanged"
            );
            Err(error)
        }
    }
}

/// Removes from the children of every node the nodes whose kind `doomed` selects.
fn detach(document: &mut Document, doomed: fn(&Kind) -> bool) {
    let gone: Vec<NodeId> = (0..document.nodes.len())
        .map(NodeId)
        .filter(|id| doomed(&document.nodes[id.0].kind))
        .collect();
    for node in &mut document.nodes {
        node.children.retain(|child| !gone.contains(child));
    }
}

#[test]
fn a_merge_that_loses_content_it_did_not_remove_is_refused() {
    let written = damaged(|_| {}).expect("an undamaged merge is accepted");
    assert_eq!(
        written,
        "<r>\n  <!-- c -->\n  <?pi x?>\n  <u a=\"1\"><v/></u>\n  <a>2</a>\n</r>"
    );
    type Damage = fn(&mut Document);
    let damages: [(&str, Damage); 4] = [
        ("a comment", |d| {
            detach(d, |k| matches!(k, Kind::Comment(_)))
        }),
        ("an instruction", |d| {
            detach(d, |k| matches!(k, Kind::ProcessingInstruction(_)));
        }),
        ("an element", |d| {
            detach(
                d,
                |k| matches!(k, Kind::Element { open, .. } if open.starts_with("<u")),
            );
        }),
        ("an attribute", |d| {
            for node in &mut d.nodes {
                if let Kind::Element { open, name_len, .. } = &mut node.kind {
                    if open.starts_with("<u") {
                        *open = "<u>".to_owned();
                        *name_len = 1;
                    }
                }
            }
        }),
    ];
    for (name, damage) in damages {
        let error = damaged(damage).expect_err(name);
        assert!(
            matches!(error, UpdateError::NotApplied { .. }),
            "{name}: {error:?}"
        );
    }
}

#[test]
fn compaction_refuses_a_node_that_is_reached_twice() {
    let mut document = Document::parse("<r><a/></r>").expect("parses");
    let root = document.root;
    let child = document.nodes[root.0].children[0];
    document.nodes[root.0].children.push(child);
    let error = document.compact().expect_err("a node is reached twice");
    assert!(matches!(error, UpdateError::NotApplied { .. }), "{error:?}");
}

#[test]
fn compaction_refuses_a_root_that_is_not_reached() {
    let mut document = Document::parse("<r><a/></r>").expect("parses");
    document.top.clear();
    let error = document.compact().expect_err("the root is not reached");
    assert!(matches!(error, UpdateError::NotApplied { .. }), "{error:?}");
}

#[test]
fn compaction_of_a_tree_that_lost_nodes_keeps_the_document_order() {
    let mut document = Document::parse("<r><a/><b/></r>").expect("parses");
    let root = document.root;
    document.nodes[root.0].children.remove(0);
    document.compact().expect("compacts");
    assert_eq!(document, Document::parse("<r><b/></r>").expect("parses"));
}

#[test]
fn an_inserted_name_takes_the_prefix_the_root_binds_to_the_namespace_of_the_value() {
    // The default namespace of the root is the namespace of the value: no prefix.
    assert_eq!(
        merged(
            "<x:R xmlns:x=\"urn:o\" xmlns=\"NS\">\n  <a>1</a>\n</x:R>",
            "<R xmlns=\"NS\"><a>1</a></R>",
            "<R xmlns=\"NS\"><a>1</a><b>2</b></R>"
        ),
        "<x:R xmlns:x=\"urn:o\" xmlns=\"NS\">\n  <a>1</a>\n  <b>2</b>\n</x:R>"
    );
    // A prefix of the root is bound to it: that prefix.
    assert_eq!(
        merged(
            "<x:R xmlns:x=\"urn:o\" xmlns:m=\"NS\">\n  <m:a>1</m:a>\n</x:R>",
            "<R xmlns=\"NS\"><a>1</a></R>",
            "<R xmlns=\"NS\"><a>1</a><b>2</b></R>"
        ),
        "<x:R xmlns:x=\"urn:o\" xmlns:m=\"NS\">\n  <m:a>1</m:a>\n  <m:b>2</m:b>\n</x:R>"
    );
    // The document does not use the namespace of the value: names are written as the name of
    // the root is.
    let (base, new) = (
        "<R xmlns=\"NS\"><a>1</a></R>",
        "<R xmlns=\"NS\"><a>1</a><b>2</b></R>",
    );
    assert_eq!(
        merged("<R>\n  <a>1</a>\n</R>", base, new),
        "<R>\n  <a>1</a>\n  <b>2</b>\n</R>",
        "no xmlns"
    );
    assert_eq!(
        merged(
            "<R xmlns=\"urn:metadata.tooling.soap.sforce.com\">\n  <a>1</a>\n</R>",
            base,
            new
        ),
        "<R xmlns=\"urn:metadata.tooling.soap.sforce.com\">\n  <a>1</a>\n  <b>2</b>\n</R>",
        "another default"
    );
    assert_eq!(
        merged("<x:R xmlns:x=\"urn:o\">\n  <x:a>1</x:a>\n</x:R>", base, new),
        "<x:R xmlns:x=\"urn:o\">\n  <x:a>1</x:a>\n  <x:b>2</x:b>\n</x:R>",
        "a prefix of another namespace"
    );
    // An update that inserts no name does not need the binding.
    assert_eq!(
        merged(
            "<R>\n  <a>1</a>\n</R>",
            "<R xmlns=\"NS\"><a>1</a></R>",
            "<R xmlns=\"NS\"><a>2</a></R>"
        ),
        "<R>\n  <a>2</a>\n</R>"
    );
}

#[test]
fn an_xsi_attribute_is_matched_by_its_namespace_and_written_with_the_prefix_of_the_document() {
    let old = format!("<r xmlns:x=\"{XSI}\">\n  <v x:type=\"xsd:int\">1</v>\n</r>");
    let side = |value: &str| format!("<r xmlns:xsi=\"{XSI}\"><v{value}>1</v></r>");
    let int = side(" xsi:type=\"xsd:int\"");
    let double = side(" xsi:type=\"xsd:double\"");
    assert_eq!(
        merged(&old, &int, &double),
        format!("<r xmlns:x=\"{XSI}\">\n  <v x:type=\"xsd:double\">1</v>\n</r>"),
        "changed"
    );
    assert_eq!(
        merged(&old, &int, &side("")),
        format!("<r xmlns:x=\"{XSI}\">\n  <v>1</v>\n</r>"),
        "removed"
    );
    let plain = format!("<r xmlns:x=\"{XSI}\">\n  <v>1</v>\n</r>");
    assert_eq!(
        merged(&plain, &side(""), &int),
        format!("<r xmlns:x=\"{XSI}\">\n  <v x:type=\"xsd:int\">1</v>\n</r>"),
        "added"
    );
}

#[test]
fn a_prefix_is_resolved_where_the_attribute_is_written() {
    let new_with = |attributes: &str| {
        format!("<r xmlns:xsi=\"{XSI}\"><o><v{attributes}>1</v></o><w{attributes}>1</w></r>")
    };
    let (base, typed) = (new_with(""), new_with(" xsi:type=\"xsd:int\""));
    let rebound = "<o xmlns:xsi=\"urn:other\">";
    // Written inside the element that rebinds `xsi`: refused.
    let error = refused(
        &format!("<r>\n  {rebound}\n    <v>1</v>\n  </o>\n  <w>1</w>\n</r>"),
        &format!("<r xmlns:xsi=\"{XSI}\"><o><v>1</v></o><w xsi:type=\"xsd:int\">1</w></r>"),
        &format!("<r xmlns:xsi=\"{XSI}\"><o><v xsi:type=\"xsd:int\">1</v></o><w xsi:type=\"xsd:int\">1</w></r>"),
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
    // Written outside it: accepted, and declared on the root.
    assert_eq!(
        merged(
            &format!("<r>\n  {rebound}\n    <v>1</v>\n  </o>\n  <w>1</w>\n</r>"),
            &base,
            &format!("<r xmlns:xsi=\"{XSI}\"><o><v>1</v></o><w xsi:type=\"xsd:int\">1</w></r>"),
        ),
        format!(
            "<r xmlns:xsi=\"{XSI}\">\n  {rebound}\n    <v>1</v>\n  </o>\n  <w xsi:type=\"xsd:int\">1</w>\n</r>"
        )
    );
    // An element that binds the namespace to `i:` gets `i:type`.
    assert_eq!(
        merged(
            &format!("<r>\n  <o xmlns:i=\"{XSI}\">\n    <v>1</v>\n  </o>\n  <w>1</w>\n</r>"),
            &base,
            &typed,
        ),
        format!(
            "<r xmlns:xsi=\"{XSI}\">\n  <o xmlns:i=\"{XSI}\">\n    <v i:type=\"xsd:int\">1</v>\n  </o>\n  <w xsi:type=\"xsd:int\">1</w>\n</r>"
        )
    );
}

#[test]
fn a_value_prefix_that_an_element_binds_elsewhere_is_refused_where_it_is_written() {
    let both = format!("xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\"");
    let side = |attribute: &str| format!("<r {both}><o><v{attribute}>1</v></o></r>");
    let error = refused(
        "<r>\n  <o xmlns:xsd=\"urn:other\">\n    <v>1</v>\n  </o>\n</r>",
        &side(""),
        &side(" xsi:type=\"xsd:int\""),
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
}

#[test]
fn a_prefix_the_root_binds_to_another_namespace_is_not_redeclared() {
    let both = format!("xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\"");
    let error = refused(
        "<r xmlns:xsd=\"urn:other\">\n  <v>1</v>\n</r>",
        &format!("<r {both}><v>1</v></r>"),
        &format!("<r {both}><v xsi:type=\"xsd:int\">1</v></r>"),
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
    // The same binding is not an error and is not declared twice.
    let old = format!("<r xmlns:xsd=\"{XSD}\">\n  <v>1</v>\n</r>");
    assert_eq!(
        merged(
            &old,
            &format!("<r {both}><v>1</v></r>"),
            &format!("<r {both}><v xsi:type=\"xsd:int\">1</v></r>")
        ),
        format!(
            "<r xmlns:xsd=\"{XSD}\" xmlns:xsi=\"{XSI}\">\n  <v xsi:type=\"xsd:int\">1</v>\n</r>"
        )
    );
}

#[test]
fn an_attribute_of_the_root_is_merged() {
    assert_eq!(
        merged(
            "<r v=\"1\" other=\"x\" xmlns=\"u\">\n  <a>1</a>\n</r>",
            "<r v=\"1\" xmlns=\"u\"><a>1</a></r>",
            "<r v=\"2\" xmlns=\"u\"><a>1</a></r>"
        ),
        "<r v=\"2\" other=\"x\" xmlns=\"u\">\n  <a>1</a>\n</r>"
    );
    assert_eq!(
        merged(
            "<r xmlns=\"u\">\n  <a>1</a>\n</r>",
            "<r xmlns=\"u\"><a>1</a></r>",
            "<r v=\"2\" xmlns=\"u\"><a>1</a></r>"
        ),
        "<r xmlns=\"u\" v=\"2\">\n  <a>1</a>\n</r>"
    );
}

#[test]
fn undeclared_content_of_an_item_follows_the_position_when_runs_of_one_length_are_paired() {
    // The runs between matches have the same length, so they are paired by position, and the
    // undeclared `u` of the first item of the document stays in the first item.
    assert_eq!(
        merged(
            "<r><a><k>A</k><u>ua</u></a><a><k>B</k></a></r>",
            "<r><a><k>A</k></a><a><k>B</k></a></r>",
            "<r><a><k>B2</k></a><a><k>A2</k></a></r>"
        ),
        "<r><a><k>B2</k><u>ua</u></a><a><k>A2</k></a></r>"
    );
}

/// The path of the error of an update whose read-back is `read_back`.
fn path_of(new: &str, read_back: Option<&str>) -> Vec<String> {
    let mut document = Document::parse("<r>\n</r>").expect("parses");
    let error = document
        .update_with("<r/>", new, |_| read_back.map(str::to_owned))
        .expect_err("the read-back differs");
    assert_eq!(document.to_xml(), "<r>\n</r>");
    match error {
        UpdateError::NotApplied { path } => path,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_result_that_does_not_read_back_names_the_first_element_that_differs() {
    let new = "<r><a><b>2</b></a><c>1</c></r>";
    let path = |read_back: Option<&str>| path_of(new, read_back);
    assert_eq!(
        path(Some("<r><a><b>3</b></a><c>1</c></r>")),
        ["r", "a", "b"]
    );
    assert_eq!(path(Some("<r><a><b>2</b></a></r>")), ["r"]);
    assert_eq!(
        path(Some("<r><a x=\"1\"><b>2</b></a><c>1</c></r>")),
        ["r", "a"]
    );
    assert_eq!(path(Some("<r><a><b>2</b></a><c>1</c><d/></r>")), ["r"]);
    assert!(path(None).is_empty());
    assert!(path(Some("<r><")).is_empty());
    let nest = |inner: &str| format!("<r>{}{inner}{}</r>", "<e>".repeat(40), "</e>".repeat(40));
    let long = path_of(&nest("x"), Some(&nest("y")));
    assert_eq!(long.len(), UpdateError::PATH_LIMIT);
    assert!(long.iter().all(|name| name == "r" || name == "e"));
}

#[test]
fn a_value_that_does_not_read_back_as_itself_is_checked_against_what_it_reads_as() {
    let (old, base, new) = (
        "<r>\n  <a>1</a>\n</r>",
        "<r><a>1</a></r>",
        "<r><a>x\r\ny</a></r>",
    );
    let canonical = "<r><a>x\ny</a></r>";
    let update = |read_back: &'static str| {
        let mut document = Document::parse(old).expect("parses");
        let outcome = document.update_using(
            base,
            new,
            |_| Some(read_back.to_owned()),
            |_| Some(canonical.to_owned()),
            &RandomState::new(),
            |_| {},
        );
        (outcome, document.to_xml())
    };
    let (outcome, text) = update(canonical);
    outcome.expect("the result reads as the serialized value reads");
    assert_eq!(text, "<r>\n  <a>x\r\ny</a>\n</r>");
    let (outcome, text) = update("<r><a>x\nz</a></r>");
    assert!(
        matches!(&outcome, Err(UpdateError::NotApplied { path }) if path == &["r", "a"]),
        "{outcome:?}"
    );
    assert_eq!(text, old);
}

/// A hash state under which every element hashes to the same value.
struct Constant;

struct ConstantHasher;

impl BuildHasher for Constant {
    type Hasher = ConstantHasher;

    fn build_hasher(&self) -> ConstantHasher {
        ConstantHasher
    }
}

impl Hasher for ConstantHasher {
    fn finish(&self) -> u64 {
        0
    }

    fn write(&mut self, _bytes: &[u8]) {}
}

#[test]
fn items_that_all_hash_alike_are_matched_only_when_they_are_equal() {
    let old = "<r>\n  <a><k>1</k><u>u1</u></a>\n  <a><k>2</k><u>u2</u></a>\n  <a><k>3</k><u>u3</u></a>\n  <a><k>4</k><u>u4</u></a>\n</r>";
    let base = "<r><a><k>1</k></a><a><k>2</k></a><a><k>3</k></a><a><k>4</k></a></r>";
    let new = "<r><a><k>7</k></a><a><k>2</k></a><a><k>3</k></a></r>";
    let expected = "<r>\n  <a><k>7</k><u>u1</u></a>\n  <a><k>2</k><u>u2</u></a>\n  <a><k>3</k><u>u3</u></a>\n</r>";
    let mut document = Document::parse(old).expect("parses");
    document
        .update_using(
            base,
            new,
            |_| Some(new.to_owned()),
            |_| None,
            &Constant,
            |_| {},
        )
        .expect("the merge is accepted");
    assert_eq!(document.to_xml(), expected);
    assert_eq!(merged(old, base, new), expected);
}

const METADATA: &str = "http://soap.sforce.com/2006/04/metadata";

/// The three texts of an update that inserts `<value xsi:type="xsd:string">t</value>` into the
/// `values` item of a `CustomMetadata` document whose `values` start tag is `<values{inner}>`.
fn inserted_value(inner: &str) -> (String, String, String) {
    let root =
        format!("<CustomMetadata xmlns=\"{METADATA}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">");
    let side =
        |extra: &str| format!("{root}<values><field>f</field>{extra}</values></CustomMetadata>");
    (
        format!("{root}<values{inner}><field>f</field></values></CustomMetadata>"),
        side(""),
        side("<value xsi:type=\"xsd:string\">t</value>"),
    )
}

#[test]
fn an_inserted_subtree_is_refused_where_it_lands_under_a_rebound_prefix() {
    for (name, inner) in [
        ("the type prefix", " xmlns:xsd=\"urn:other\""),
        ("the instance prefix", " xmlns:xsi=\"urn:other\""),
    ] {
        let (old, base, new) = inserted_value(inner);
        let error = refused(&old, &base, &new);
        assert!(matches!(error, UpdateError::Namespace), "{name}: {error:?}");
    }
}

#[test]
fn an_inserted_attribute_takes_the_prefix_the_document_binds_where_it_lands() {
    let (old, base, new) = inserted_value(&format!(" xmlns:i=\"{XSI}\""));
    assert_eq!(
        merged(&old, &base, &new),
        old.replace(
            "</values>",
            "<value i:type=\"xsd:string\">t</value></values>"
        )
    );
}

#[test]
fn an_inserted_subtree_with_no_declaration_where_it_lands_is_written_as_it_is() {
    let (old, base, new) = inserted_value("");
    assert_eq!(merged(&old, &base, &new), new);
}

#[test]
fn a_replaced_element_is_refused_where_it_lands_under_a_rebound_prefix() {
    let root = format!("<r xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">");
    let side = |inner: &str| format!("{root}<o{inner}><p>t</p></o></r>");
    let (base, new) = (
        side(""),
        format!("{root}<o><p><v xsi:type=\"xsd:int\">1</v></p></o></r>"),
    );
    for (name, inner) in [
        ("the type prefix", " xmlns:xsd=\"urn:other\""),
        ("the instance prefix", " xmlns:xsi=\"urn:other\""),
    ] {
        let error = refused(&side(inner), &base, &new);
        assert!(matches!(error, UpdateError::Namespace), "{name}: {error:?}");
    }
    assert_eq!(
        merged(&side(&format!(" xmlns:i=\"{XSI}\"")), &base, &new),
        format!("{root}<o xmlns:i=\"{XSI}\"><p><v i:type=\"xsd:int\">1</v></p></o></r>")
    );
}

#[test]
fn a_processing_instruction_in_a_retexted_leaf_goes_with_the_text_as_a_comment_does() {
    for inside in ["<!-- c -->", "<?pi x?>"] {
        assert_eq!(
            merged(
                &format!("<r>\n  <a>1{inside}</a>\n</r>"),
                "<r><a>1</a></r>",
                "<r><a>2</a></r>"
            ),
            "<r>\n  <a>2</a>\n</r>",
            "{inside}"
        );
    }
}

#[test]
fn a_leaf_that_holds_a_processing_instruction_keeps_it_when_it_gets_children() {
    for inside in ["<!-- c -->", "<?pi x?>"] {
        assert_eq!(
            merged(
                &format!("<r>\n  <o>{inside}</o>\n</r>"),
                "<r><o/></r>",
                "<r><o><x>1</x></o></r>"
            ),
            format!("<r>\n  <o>{inside}<x>1</x></o>\n</r>")
        );
    }
}

#[test]
fn an_element_that_loses_text_and_gets_children_keeps_a_processing_instruction() {
    for inside in ["<!-- c -->", "<?pi x?>"] {
        assert_eq!(
            merged(
                &format!("<r>\n  <o>old{inside}</o>\n</r>"),
                "<r><o>old</o></r>",
                "<r><o><x>1</x></o></r>"
            ),
            format!("<r>\n  <o>{inside}<x>1</x></o>\n</r>")
        );
    }
}

#[test]
fn a_replaced_element_is_checked_against_the_declarations_it_keeps() {
    let root = format!("<r xmlns:xsd=\"{XSD}\" xmlns:xsi=\"{XSI}\">");
    let base = format!("{root}<o/></r>");
    let new = format!("{root}<o><v xsi:type=\"xsd:int\">1</v></o></r>");
    // The replaced element keeps a declaration that binds `xsd` to another namespace than the
    // value does, and the subtree writes `xsd`.
    let error = refused(
        &format!("{root}<o xmlns:xsd=\"urn:other\"/></r>"),
        &base,
        &new,
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
    // The kept declaration binds `xsd` to the namespace the value binds it to.
    assert_eq!(
        merged(&format!("{root}<o xmlns:xsd=\"{XSD}\"/></r>"), &base, &new),
        format!("{root}<o xmlns:xsd=\"{XSD}\"><v xsi:type=\"xsd:int\">1</v></o></r>")
    );
    // An element that is merged in place is checked at the element that is written.
    let error = refused(
        &format!("{root}<o xmlns:xsd=\"urn:other\"><v>1</v></o></r>"),
        &format!("{root}<o><v>1</v></o></r>"),
        &new,
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
}

#[test]
fn an_inserted_element_is_refused_where_an_ancestor_rebinds_the_default_namespace() {
    let (base, new) = (
        "<R xmlns=\"NS\"><o><a>1</a></o></R>",
        "<R xmlns=\"NS\"><o><a>1</a><b>2</b></o></R>",
    );
    for (name, open) in [
        ("another namespace", "<o xmlns=\"urn:other\">"),
        ("no namespace", "<o xmlns=\"\">"),
    ] {
        let old = format!("<R xmlns=\"NS\">\n  {open}\n    <a>1</a>\n  </o>\n</R>");
        let error = refused(&old, base, new);
        assert!(matches!(error, UpdateError::Namespace), "{name}: {error:?}");
    }
    // The same default namespace again changes nothing.
    assert_eq!(
        merged(
            "<R xmlns=\"NS\">\n  <o xmlns=\"NS\">\n    <a>1</a>\n  </o>\n</R>",
            base,
            new
        ),
        "<R xmlns=\"NS\">\n  <o xmlns=\"NS\">\n    <a>1</a>\n    <b>2</b>\n  </o>\n</R>"
    );
}

#[test]
fn an_inserted_element_is_refused_where_an_ancestor_rebinds_the_prefix_of_its_name() {
    let (base, new) = (
        "<R xmlns=\"NS\"><o><a>1</a></o></R>",
        "<R xmlns=\"NS\"><o><a>1</a><b>2</b></o></R>",
    );
    let error = refused(
        "<m:R xmlns:m=\"NS\">\n  <m:o xmlns:m=\"urn:other\">\n    <m:a>1</m:a>\n  </m:o>\n</m:R>",
        base,
        new,
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
    assert_eq!(
        merged(
            "<m:R xmlns:m=\"NS\">\n  <m:o xmlns:m=\"NS\">\n    <m:a>1</m:a>\n  </m:o>\n</m:R>",
            base,
            new
        ),
        "<m:R xmlns:m=\"NS\">\n  <m:o xmlns:m=\"NS\">\n    <m:a>1</m:a>\n    <m:b>2</m:b>\n  </m:o>\n</m:R>"
    );
}

#[test]
fn a_prefix_that_the_name_of_an_inserted_element_holds_is_checked_as_an_attribute_prefix_is() {
    let root = "<R xmlns=\"NS\" xmlns:x=\"urn:a\">";
    let base = format!("{root}<o><a>1</a></o></R>");
    let new = format!("{root}<o><a>1</a><x:b>2</x:b></o></R>");
    let error = refused(
        &format!("{root}\n  <o xmlns:x=\"urn:b\">\n    <a>1</a>\n  </o>\n</R>"),
        &base,
        &new,
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
    assert_eq!(
        merged(
            &format!("{root}\n  <o>\n    <a>1</a>\n  </o>\n</R>"),
            &base,
            &new
        ),
        format!("{root}\n  <o>\n    <a>1</a>\n    <x:b>2</x:b>\n  </o>\n</R>")
    );
}

#[test]
fn a_prefix_that_nothing_declares_is_written_as_the_value_has_it() {
    // The value leaves `x` unbound, so the element is no more in a namespace in the result than
    // it is in the value; the update writes the name as it is and does not declare `x`.
    assert_eq!(
        merged(
            "<R xmlns=\"NS\">\n  <a>1</a>\n</R>",
            "<R xmlns=\"NS\"><a>1</a></R>",
            "<R xmlns=\"NS\"><a>1</a><x:b>2</x:b></R>"
        ),
        "<R xmlns=\"NS\">\n  <a>1</a>\n  <x:b>2</x:b>\n</R>"
    );
}

#[test]
fn an_unprefixed_xsi_type_value_is_resolved_through_the_default_namespace() {
    let root = format!("<R xmlns=\"NS\" xmlns:xsi=\"{XSI}\">");
    let base = format!("{root}<o><v>1</v></o></R>");
    let new = format!("{root}<o><v xsi:type=\"int\">1</v></o></R>");
    let error = refused(
        &format!("{root}\n  <o xmlns=\"urn:other\">\n    <v>1</v>\n  </o>\n</R>"),
        &base,
        &new,
    );
    assert!(matches!(error, UpdateError::Namespace), "{error:?}");
    assert_eq!(
        merged(
            &format!("{root}\n  <o>\n    <v>1</v>\n  </o>\n</R>"),
            &base,
            &new
        ),
        format!("{root}\n  <o>\n    <v xsi:type=\"int\">1</v>\n  </o>\n</R>")
    );
}

#[test]
fn an_insertion_into_mixed_content_adds_no_whitespace() {
    let base = "<r><p><b>x</b></p></r>";
    let old = "<r>\n  <p>hello <b>x</b> world</p>\n</r>";
    assert_eq!(
        merged(old, base, "<r><p><a>1</a><b>x</b></p></r>"),
        "<r>\n  <p>hello <a>1</a><b>x</b> world</p>\n</r>",
        "before an element"
    );
    assert_eq!(
        merged(old, base, "<r><p><b>x</b><c>2</c></p></r>"),
        "<r>\n  <p>hello <b>x</b><c>2</c> world</p>\n</r>",
        "after an element"
    );
    // Whitespace stands before the neighbour but gives no layout (five spaces are not a whole
    // number of units at depth 2), and text follows the neighbour.
    assert_eq!(
        merged(
            "<r>\n  <p>\n     <b>x</b> tail</p>\n</r>",
            base,
            "<r><p><b>x</b><c>2</c></p></r>"
        ),
        "<r>\n  <p>\n     <b>x</b><c>2</c> tail</p>\n</r>",
        "after an element that whitespace precedes"
    );
}

#[test]
fn an_insertion_into_a_compact_document_that_ends_with_a_newline_adds_no_whitespace() {
    let (old, base) = ("<r><a>1</a></r>\n", "<r><a>1</a></r>");
    assert_eq!(
        merged(old, base, "<r><a>1</a><b>2</b></r>"),
        "<r><a>1</a><b>2</b></r>\n",
        "after an element"
    );
    assert_eq!(
        merged(old, base, "<r><b>2</b><a>1</a></r>"),
        "<r><b>2</b><a>1</a></r>\n",
        "before an element"
    );
    assert_eq!(
        merged(
            "<r><o/></r>\n",
            "<r><o/></r>",
            "<r><o><x><y>1</y></x></o></r>"
        ),
        "<r><o><x><y>1</y></x></o></r>\n",
        "a replaced element"
    );
}
