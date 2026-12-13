//! Changes of the text that leave the content as it was do not change the digests.

use super::{
    against_retrieved_workflow, against_workflow, digests_as, edited, edited_retrieved,
    retrieved_workflow, WORKFLOW,
};
use busbar_sf_types::canonical::{Comparison, Options};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::metadata::lwc::LightningComponentBundle;

#[test]
fn the_same_text_is_the_same() {
    assert_eq!(
        against_retrieved_workflow(&retrieved_workflow()),
        Comparison::Same
    );
}

#[test]
fn white_space_between_elements_comments_and_the_declaration_do_not_count() {
    let retrieved = retrieved_workflow();
    let compact: String = retrieved
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("")
        .replace(r#"<?xml version="1.0" encoding="UTF-8"?>"#, "");
    assert_eq!(against_retrieved_workflow(&compact), Comparison::Same);

    let commented = edited_retrieved("<alerts>", "<!-- an alert --><?tool hint?><alerts>");
    assert_eq!(against_retrieved_workflow(&commented), Comparison::Same);
}

#[test]
fn ends_of_lines_are_read_as_line_feeds() {
    assert_eq!(
        against_retrieved_workflow(&retrieved_workflow().replace('\n', "\r\n")),
        Comparison::Same
    );
}

#[test]
fn the_order_of_the_fields_of_an_element_does_not_count() {
    let moved = edited(
        "        <fullName>Notify_Owner</fullName>\n        <ccEmails>first@example.com</ccEmails>",
        "        <ccEmails>first@example.com</ccEmails>\n        <fullName>Notify_Owner</fullName>",
    );
    assert_eq!(against_workflow(&moved), Comparison::Same);
}

#[test]
fn the_items_of_a_list_with_other_elements_between_them_are_one_list() {
    let split = edited(
        "        <ccEmails>second@example.com</ccEmails>\n        <description>Tell the owner &amp; the team</description>",
        "        <description>Tell the owner &amp; the team</description>\n        <ccEmails>second@example.com</ccEmails>",
    );
    assert_eq!(against_workflow(&split), Comparison::Same);
}

#[test]
fn a_namespace_prefix_does_not_count() {
    let mut prefixed = String::new();
    let mut rest = retrieved_workflow().replace("<Workflow xmlns=", "<Workflow xmlns:md=");
    while let Some(at) = rest.find('<') {
        prefixed.push_str(&rest[..=at]);
        rest = rest[at + 1..].to_owned();
        if rest.starts_with('/') {
            prefixed.push('/');
            rest.remove(0);
        }
        if rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
            prefixed.push_str("md:");
        }
    }
    prefixed.push_str(&rest);
    assert!(prefixed.contains("<md:criteriaItems>"));
    assert_eq!(against_retrieved_workflow(&prefixed), Comparison::Same);
}

#[test]
fn the_namespace_of_the_root_element_counts() {
    let retrieved = retrieved_workflow();
    let none = retrieved.replace(r#" xmlns="http://soap.sforce.com/2006/04/metadata""#, "");
    assert!(!none.contains("xmlns"));
    assert_eq!(against_retrieved_workflow(&none), Comparison::Different);
    let other = retrieved.replace("2006/04/metadata", "2006/04/other");
    assert_eq!(against_retrieved_workflow(&other), Comparison::Different);
}

#[test]
fn a_cdata_section_and_references_are_the_text_they_stand_for() {
    let cdata = edited(
        "Tell the owner &amp; the team",
        "<![CDATA[Tell the owner & the team]]>",
    );
    assert_eq!(against_workflow(&cdata), Comparison::Same);
    let referenced = edited(
        "Tell the owner &amp; the team",
        "Tell the owner &#38; the &#x74;eam",
    );
    assert_eq!(against_workflow(&referenced), Comparison::Same);
    let split = edited(
        "Tell the owner &amp; the team",
        "Tell the <![CDATA[owner &]]> the team",
    );
    assert_eq!(against_workflow(&split), Comparison::Same);
}

#[test]
fn lexical_forms_of_one_boolean_are_one_value() {
    let one = edited("<protected>true</protected>", "<protected>1</protected>");
    assert_eq!(against_workflow(&one), Comparison::Same);
    let spaced = edited(
        "<protected>false</protected>",
        "<protected> 0\n</protected>",
    );
    assert_eq!(against_workflow(&spaced), Comparison::Same);
}

#[test]
fn the_items_of_a_set_may_be_in_any_order() {
    let start = WORKFLOW.find("    <alerts>").expect("an alert");
    let middle = WORKFLOW[start + 1..]
        .find("    <alerts>")
        .map(|at| at + start + 1)
        .expect("a second alert");
    let end = WORKFLOW.find("    <rules>").expect("a rule");
    let swapped = format!(
        "{}{}{}{}",
        &WORKFLOW[..start],
        &WORKFLOW[middle..end],
        &WORKFLOW[start..middle],
        &WORKFLOW[end..]
    );
    assert_ne!(swapped, WORKFLOW);
    assert_eq!(against_workflow(&swapped), Comparison::Same);
}

const BUNDLE: &str = r#"<LightningComponentBundle xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>59.0</apiVersion>
    <isExposed>true</isExposed>
    <masterLabel>Order Summary</masterLabel>
    <targets>
        <target>lightning__RecordPage</target>
    </targets>
    <targetConfigs>
        <targetConfig targets="lightning__RecordPage">
            <property name="title" type="String" default="Orders" label="Title"/>
        </targetConfig>
    </targetConfigs>
</LightningComponentBundle>"#;

fn bundle(xml: &str) -> busbar_sf_types::canonical::Digests {
    digests_as(xml, LightningComponentBundle::DESCRIPTOR, &Options::new())
}

#[test]
fn the_order_and_quotes_of_attributes_do_not_count() {
    let rewritten = BUNDLE.replace(
        r#"<property name="title" type="String" default="Orders" label="Title"/>"#,
        "<property label='Title' default=\"Orders\" type='String'\n   name=\"title\"></property>",
    );
    assert_eq!(
        bundle(BUNDLE).compare(&bundle(&rewritten)),
        Comparison::Same
    );
}

#[test]
fn lexical_forms_of_one_number_are_one_value() {
    for form in ["59", "59.00", "+059.0", "5.9E1", " 59.0 "] {
        let rewritten = BUNDLE.replace("<apiVersion>59.0<", &format!("<apiVersion>{form}<"));
        assert_eq!(
            bundle(BUNDLE).compare(&bundle(&rewritten)),
            Comparison::Same,
            "{form}"
        );
    }
}
