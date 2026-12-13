//! Tests of [`Document`]: what [`Document::to_xml`] preserves, each limit, and each refusal.

use std::fs;

use busbar_sf_types::document::{Document, DocumentError, Limits};

mod fixture_files;

use fixture_files::fixture_path;

fn round_trip(xml: &str) {
    let document = Document::parse(xml).unwrap_or_else(|error| panic!("{xml:?}: {error}"));
    assert_eq!(document.to_xml(), xml);
}

#[test]
fn the_xml_declaration_is_kept_as_written() {
    round_trip("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<a/>");
    round_trip("<?xml version='1.0'   encoding='UTF-8' standalone='yes' ?><a/>");
}

#[test]
fn a_byte_order_mark_is_kept() {
    let with_mark = "\u{feff}<?xml version=\"1.0\"?>\n<a/>";
    round_trip(with_mark);
    round_trip("\u{feff}<a/>");
    assert_eq!(Document::parse("<a/>").expect("parses").to_xml(), "<a/>");
}

#[test]
fn comments_are_kept_in_every_position() {
    round_trip("<!-- before --><a><!-- inside -->text<!----></a><!-- after -->");
    round_trip("<a>\n  <!-- a -\n  comment -->\n</a>");
}

#[test]
fn cdata_sections_are_kept() {
    round_trip("<a><![CDATA[<not> & markup]]></a>");
    round_trip("<a>text<![CDATA[]]>more<![CDATA[ ]]></a>");
}

#[test]
fn processing_instructions_are_kept() {
    round_trip("<?before  one two ?><a><?inside?></a><?after x=\"y\"?>");
}

#[test]
fn attribute_order_and_quoting_are_kept() {
    round_trip("<a z=\"1\" a='2' m = \"3\"\n   b=\"4\"/>");
    round_trip("<a b=\"it's\" c='say \"hi\"'></a>");
    round_trip("<a   xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:nil=\"true\"/>");
}

#[test]
fn entity_and_character_reference_forms_are_kept() {
    round_trip("<a>&amp; &lt; &gt; &quot; &apos; &#65; &#x41; &#x0041;</a>");
    round_trip("<a b=\"&amp;&#10;&#x9;&quot;\">&#65;&amp;</a>");
    assert_eq!(
        Document::parse("<a>&#X41;</a>"),
        Err(DocumentError::NotWellFormed { offset: 3 })
    );
}

#[test]
fn every_whitespace_run_is_kept() {
    round_trip("  \n<a>\n\t<b> x  y </b>\r\n   <c>  </c>\n</a>  \r\n\n");
    round_trip("<a  >text</a  >");
    round_trip("<a\n\tb=\"1\"\n>text</a\n>");
}

#[test]
fn empty_elements_keep_their_form() {
    round_trip("<a><b/><b></b><b /><b\n/><b></b ></a>");
}

#[test]
fn the_presence_of_a_final_newline_is_kept() {
    round_trip("<a/>");
    round_trip("<a/>\n");
    round_trip("<a/>\n\n");
    round_trip("<a/>\r\n");
}

#[test]
fn text_with_prefixes_and_nested_elements_is_kept() {
    round_trip(
        "<md:a xmlns:md=\"urn:md\"><md:b>1</md:b><md:b>2</md:b><c><d><e>x</e></d></c></md:a>",
    );
}

#[test]
fn non_ascii_text_is_kept() {
    round_trip("<a b=\"é\">日本語 \u{1F600}</a>");
}

#[test]
fn the_root_names_are_read_as_written() {
    let document = Document::parse("<md:ApexClass xmlns:md=\"urn:md\"/>").expect("parses");
    assert_eq!(document.root_name(), "md:ApexClass");
    assert_eq!(document.root_local_name(), "ApexClass");
    let document = Document::parse("<!-- c --><ApexClass/>").expect("parses");
    assert_eq!(document.root_name(), "ApexClass");
    assert_eq!(document.root_local_name(), "ApexClass");
}

#[test]
fn a_document_is_cloned_and_compared_by_its_text() {
    let german = fs::read_to_string(fixture_path(
        "retrieved/68.0/objectTranslations/Account-de.objectTranslation",
    ))
    .expect("the fixture is readable");
    let japanese = fs::read_to_string(fixture_path(
        "retrieved/68.0/objectTranslations/Account-ja.objectTranslation",
    ))
    .expect("the fixture is readable");
    let document = Document::parse(&german).expect("parses");
    assert_eq!(document.clone(), document);
    assert_ne!(document, Document::parse(&japanese).expect("parses"));
}

/// `depth` elements open at the deepest point.
fn nested(depth: usize) -> String {
    format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth))
}

#[test]
fn a_depth_over_the_call_stack_is_held_in_the_heap() {
    let limits = Limits::DEFAULT.with_max_depth(200_000);
    let xml = nested(100_000);
    let document = Document::parse_within(&xml, &limits).expect("parses");
    assert_eq!(document.to_xml(), xml);
    let copy = document.clone();
    assert_eq!(copy, document);
    drop(copy);
    drop(document);
}

#[test]
fn the_default_limits_are_the_documented_values() {
    assert_eq!(Limits::default(), Limits::DEFAULT);
    assert_eq!(Limits::DEFAULT.max_input_bytes(), 32 * 1024 * 1024);
    assert_eq!(Limits::DEFAULT.max_depth(), 128);
    assert_eq!(Limits::DEFAULT.max_name_len(), 255);
    assert_eq!(Limits::DEFAULT.max_attributes(), 64);
    assert_eq!(Limits::DEFAULT.max_nodes(), 4_000_000);
}

#[test]
fn display_writes_the_text_of_to_xml() {
    for xml in [
        "<a/>",
        "\u{feff}<?xml version=\"1.0\"?>\n<!-- c -->\n<a x='1'>\r\n  <b>&amp;</b>\n</a>\n",
    ] {
        let document = Document::parse(xml).expect("parses");
        assert_eq!(document.to_string(), document.to_xml());
        assert_eq!(format!("{document}"), xml);
    }
}

#[test]
fn from_str_is_parse() {
    let xml = "<a x=\"1\"><b/></a>";
    let parsed: Document = xml.parse().expect("parses");
    assert_eq!(parsed, Document::parse(xml).expect("parses"));
    assert_eq!("<a>".parse::<Document>(), Document::parse("<a>"));
    assert_eq!(
        "<a><b></a>".parse::<Document>(),
        Err(DocumentError::NotWellFormed { offset: 6 })
    );
    assert_eq!("".parse::<Document>(), Err(DocumentError::NoRoot));
}

#[test]
fn debug_writes_the_root_name_and_node_count_and_no_content() {
    let marker = "m4rk3r-c0ntent";
    let xml = format!(
        "<?xml version=\"1.0\"?>\n<md:root a=\"{marker}\"><!--{marker}--><b>{marker}</b></md:root>"
    );
    let document = Document::parse(&xml).expect("parses");
    let debug = format!("{document:?}");
    let pretty = format!("{document:#?}");
    for text in [&debug, &pretty] {
        assert!(!text.contains(marker), "{text}");
        assert!(text.contains("md:root"), "{text}");
    }
    // Declaration, newline, root, comment, b, its text.
    assert_eq!(debug, "Document { root: \"md:root\", nodes: 6 }");
}

#[test]
fn each_with_method_changes_its_limit_alone() {
    let limits = Limits::DEFAULT
        .with_max_input_bytes(1)
        .with_max_depth(2)
        .with_max_name_len(3)
        .with_max_attributes(4)
        .with_max_nodes(5);
    assert_eq!(limits.max_input_bytes(), 1);
    assert_eq!(limits.max_depth(), 2);
    assert_eq!(limits.max_name_len(), 3);
    assert_eq!(limits.max_attributes(), 4);
    assert_eq!(limits.max_nodes(), 5);
    assert_eq!(
        Limits::DEFAULT.with_max_depth(7).with_max_depth(128),
        Limits::DEFAULT
    );
    const CONST_LIMITS: Limits = Limits::DEFAULT.with_max_nodes(9);
    assert_eq!(CONST_LIMITS.max_nodes(), 9);
}

#[test]
fn input_bytes_at_the_limit_are_accepted_and_one_past_is_refused() {
    let at_limit = "<a>123</a>";
    let limits = Limits::DEFAULT.with_max_input_bytes(at_limit.len());
    assert!(Document::parse_within(at_limit, &limits).is_ok());
    assert_eq!(
        Document::parse_within("<a>1234</a>", &limits),
        Err(DocumentError::InputTooLarge {
            limit: at_limit.len()
        })
    );
}

#[test]
fn depth_at_the_limit_is_accepted_and_one_past_is_refused() {
    let limits = Limits::DEFAULT.with_max_depth(5);
    assert!(Document::parse_within(&nested(5), &limits).is_ok());
    assert_eq!(
        Document::parse_within(&nested(6), &limits),
        Err(DocumentError::TooDeep { limit: 5 })
    );
    let empty_at_depth = format!("{}<a/>{}", "<a>".repeat(5), "</a>".repeat(5));
    assert_eq!(
        Document::parse_within(&empty_at_depth, &limits),
        Err(DocumentError::TooDeep { limit: 5 })
    );
    assert!(Document::parse(&nested(128)).is_ok());
    assert_eq!(
        Document::parse(&nested(129)),
        Err(DocumentError::TooDeep { limit: 128 })
    );
}

#[test]
fn element_name_length_at_the_limit_is_accepted_and_one_past_is_refused() {
    let limits = Limits::DEFAULT.with_max_name_len(4);
    assert!(Document::parse_within("<abcd/>", &limits).is_ok());
    assert!(Document::parse_within("<p:bc/>", &limits).is_ok());
    assert_eq!(
        Document::parse_within("<abcde/>", &limits),
        Err(DocumentError::NameTooLong { limit: 4 })
    );
    assert_eq!(
        Document::parse_within("<a><abcde></abcde></a>", &limits),
        Err(DocumentError::NameTooLong { limit: 4 })
    );
    assert!(Document::parse(&format!("<{}/>", "n".repeat(255))).is_ok());
    assert_eq!(
        Document::parse(&format!("<{}/>", "n".repeat(256))),
        Err(DocumentError::NameTooLong { limit: 255 })
    );
}

#[test]
fn attribute_name_length_at_the_limit_is_accepted_and_one_past_is_refused() {
    let limits = Limits::DEFAULT.with_max_name_len(4);
    assert!(Document::parse_within("<a abcd=\"1\"/>", &limits).is_ok());
    assert_eq!(
        Document::parse_within("<a abcde=\"1\"/>", &limits),
        Err(DocumentError::NameTooLong { limit: 4 })
    );
}

#[test]
fn attributes_per_element_at_the_limit_are_accepted_and_one_past_is_refused() {
    let limits = Limits::DEFAULT.with_max_attributes(3);
    assert!(Document::parse_within("<a a=\"1\" b=\"2\" c=\"3\"/>", &limits).is_ok());
    assert_eq!(
        Document::parse_within("<a a=\"1\" b=\"2\" c=\"3\" d=\"4\"/>", &limits),
        Err(DocumentError::TooManyAttributes { limit: 3 })
    );
    assert_eq!(
        Document::parse_within("<r><a a=\"1\" b=\"2\" c=\"3\" d=\"4\"></a></r>", &limits),
        Err(DocumentError::TooManyAttributes { limit: 3 })
    );
}

#[test]
fn nodes_at_the_limit_are_accepted_and_one_past_is_refused() {
    // The root, two children and the text of the first: four nodes.
    let xml = "<a><b>1</b><c/></a>";
    let at_limit = Limits::DEFAULT.with_max_nodes(4);
    assert!(Document::parse_within(xml, &at_limit).is_ok());
    assert_eq!(
        Document::parse_within(xml, &Limits::DEFAULT.with_max_nodes(3)),
        Err(DocumentError::TooManyNodes { limit: 3 })
    );
}

#[test]
fn comments_text_instructions_and_declaration_count_as_nodes() {
    let xml = "<?xml version=\"1.0\"?>\n<!--c--><?p?><a><![CDATA[x]]> t </a>";
    // Declaration, newline, comment, instruction, root, CDATA, text.
    let at_limit = Limits::DEFAULT.with_max_nodes(7);
    assert!(Document::parse_within(xml, &at_limit).is_ok());
    assert_eq!(
        Document::parse_within(xml, &Limits::DEFAULT.with_max_nodes(6)),
        Err(DocumentError::TooManyNodes { limit: 6 })
    );
}

#[test]
fn text_and_references_between_two_nodes_are_one_node() {
    let limits = Limits::DEFAULT.with_max_nodes(2);
    assert!(Document::parse_within("<a>x &amp; y &#65; z</a>", &limits).is_ok());
}

#[test]
fn a_document_type_declaration_is_refused() {
    assert_eq!(
        Document::parse("<!DOCTYPE a><a/>"),
        Err(DocumentError::DocumentTypeDeclaration)
    );
    assert_eq!(
        Document::parse("<?xml version=\"1.0\"?>\n<!DOCTYPE a [<!ENTITY e \"x\">]>\n<a>&e;</a>"),
        Err(DocumentError::DocumentTypeDeclaration)
    );
}

#[test]
fn a_text_with_no_root_element_is_refused() {
    for xml in [
        "",
        "  \n",
        "<!-- only a comment -->",
        "<?xml version=\"1.0\"?>",
        "<?p?>",
    ] {
        assert_eq!(Document::parse(xml), Err(DocumentError::NoRoot), "{xml:?}");
    }
}

#[test]
fn content_after_the_root_other_than_whitespace_comments_and_instructions_is_refused() {
    for xml in [
        "<a/><b/>",
        "<a></a><a></a>",
        "<a/>text",
        "<a/> x ",
        "<a/>&amp;",
        "<a/><![CDATA[x]]>",
    ] {
        assert_eq!(
            Document::parse(xml),
            Err(DocumentError::TrailingContent),
            "{xml:?}"
        );
    }
    round_trip("<a/> \n<!-- c -->\n<?p x?>\n");
}

#[test]
fn text_that_is_not_well_formed_is_refused_with_the_byte_offset() {
    assert_eq!(
        Document::parse("<a><b></a>"),
        Err(DocumentError::NotWellFormed { offset: 6 })
    );
    assert_eq!(
        Document::parse("<a>"),
        Err(DocumentError::NotWellFormed { offset: 3 })
    );
    assert_eq!(
        Document::parse("text<a/>"),
        Err(DocumentError::NotWellFormed { offset: 0 })
    );
    assert_eq!(
        Document::parse("<a/><?xml version=\"1.0\"?>"),
        Err(DocumentError::NotWellFormed { offset: 4 })
    );
    assert_eq!(
        Document::parse("<a b=\"1\" b=\"2\"/>"),
        Err(DocumentError::NotWellFormed { offset: 0 })
    );
    assert!(matches!(
        Document::parse("</a>"),
        Err(DocumentError::NotWellFormed { .. })
    ));
    assert!(matches!(
        Document::parse("<a b=1/>"),
        Err(DocumentError::NotWellFormed { .. })
    ));
}

#[test]
fn the_offset_counts_a_byte_order_mark() {
    assert_eq!(
        Document::parse("\u{feff}<a>"),
        Err(DocumentError::NotWellFormed { offset: 6 })
    );
}

#[test]
fn no_error_holds_text_of_the_document() {
    let secret = "s3cr3t-token-value";
    let limits = Limits::DEFAULT
        .with_max_input_bytes(40)
        .with_max_depth(2)
        .with_max_name_len(8)
        .with_max_attributes(1)
        .with_max_nodes(3);
    let documents = [
        format!("<a>{secret}{secret}{secret}</a>"),
        format!("<a><b><{secret}/></b></a>"),
        format!("<{secret}/>"),
        format!("<a {secret}=\"1\"/>"),
        format!("<a x=\"1\" {secret}=\"2\"/>"),
        format!("<a>{secret}<b/>{secret}<b/></a>"),
        format!("<a>{secret}</b>"),
        format!("<!DOCTYPE {secret}><a/>"),
        format!("<!--{secret}-->"),
        format!("<a/>{secret}"),
        format!("<a/><{secret}/>"),
        format!("{secret}<a/>"),
    ];
    for xml in &documents {
        let error = Document::parse_within(xml, &limits).expect_err(xml);
        assert!(!format!("{error}").contains(secret), "{error}");
        assert!(!format!("{error:?}").contains(secret), "{error:?}");
    }
    let error = Document::parse(&format!("<a>{secret}</b>")).expect_err("mismatched");
    assert!(!format!("{error}{error:?}").contains(secret));
}

#[test]
fn a_reference_that_is_not_well_formed_is_refused_at_its_offset() {
    for (xml, offset) in [
        ("<a>&foo;</a>", 3),
        ("<a>x&foo;y</a>", 4),
        ("<a>&#0;</a>", 3),
        ("<a>&#xD800;</a>", 3),
        ("<a>&#xFFFE;</a>", 3),
        ("<a>&#x110000;</a>", 3),
        ("<a>&#1;</a>", 3),
        ("\u{feff}<a>&foo;</a>", 6),
    ] {
        assert_eq!(
            Document::parse(xml),
            Err(DocumentError::NotWellFormed { offset }),
            "{xml:?}"
        );
    }
}

#[test]
fn a_reference_in_an_attribute_value_that_is_not_well_formed_is_refused() {
    for xml in [
        "<a b=\"&foo;\"/>",
        "<a b=\"&#0;\"/>",
        "<a b='&#xD800;'/>",
        "<a b=\"x &amp; &foo; y\"/>",
        "<a b=\"&amp\"/>",
    ] {
        assert_eq!(
            Document::parse(xml),
            Err(DocumentError::NotWellFormed { offset: 0 }),
            "{xml:?}"
        );
    }
}

#[test]
fn a_comment_containing_two_hyphens_is_refused() {
    assert!(matches!(
        Document::parse("<a><!-- x -- y --></a>"),
        Err(DocumentError::NotWellFormed { .. })
    ));
    assert!(matches!(
        Document::parse("<a><!-- x --- --></a>"),
        Err(DocumentError::NotWellFormed { .. })
    ));
    assert!(matches!(
        Document::parse("<a>\n  <!-- a --\n  comment -->\n</a>"),
        Err(DocumentError::NotWellFormed { .. })
    ));
}

#[test]
fn a_less_than_sign_in_an_attribute_value_is_refused() {
    for xml in ["<a b=\"<\"/>", "<a b='x<y'/>", "<a b=\"<\">t</a>"] {
        assert_eq!(
            Document::parse(xml),
            Err(DocumentError::NotWellFormed { offset: 0 }),
            "{xml:?}"
        );
    }
}

#[test]
fn predefined_entities_and_legal_character_references_are_kept_as_written() {
    round_trip("<a>&amp;&lt;&gt;&quot;&apos;&#39;&#xA;&#xa;&#10;&#x9;&#xD;&#x20AC;&#x10FFFF;</a>");
    round_trip("<a b=\"&amp;&lt;&gt;&quot;&apos;&#39;&#xA;&#x9;\" c='&#x1F600;'>t</a>");
    round_trip("<a><!-- a - b - c --></a>");
}
