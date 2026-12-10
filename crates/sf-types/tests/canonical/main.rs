//! The canonical form of a metadata document: what does not change its digests, what does,
//! how lists are read by their semantics, every problem of a document that has none, the
//! options, and the digests of a child read as a component of its own.
//!
//! Every name and value in [`WORKFLOW`] is invented. The tests that need no more than a valid
//! document read one that an org returned.

use std::fs;

#[path = "../fixture_files/mod.rs"]
mod fixture_files;

mod children;
mod content;
mod digests;
mod formatting;
mod lists;
mod options;
mod problems;
mod shuffles;

use busbar_sf_types::canonical::{self, Comparison, Digests, Error, Options};
use busbar_sf_types::descriptor::{Described, TypeDescriptor};
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::automation::Workflow;
use fixture_files::fixture_path;

/// A workflow with two alerts and one rule: the alerts and the rules are sets keyed by
/// `fullName`, and `ccEmails`, `recipients`, `actions` and `criteriaItems` are unclassified.
pub const WORKFLOW: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Workflow xmlns="http://soap.sforce.com/2006/04/metadata">
    <alerts>
        <fullName>Notify_Owner</fullName>
        <ccEmails>first@example.com</ccEmails>
        <ccEmails>second@example.com</ccEmails>
        <description>Tell the owner &amp; the team</description>
        <protected>false</protected>
        <recipients>
            <type>owner</type>
        </recipients>
        <senderType>CurrentUser</senderType>
        <template>Templates/Owner_Notice</template>
    </alerts>
    <alerts>
        <fullName>Notify_Team</fullName>
        <description>Tell the team</description>
        <protected>true</protected>
        <recipients>
            <type>owner</type>
        </recipients>
        <senderType>CurrentUser</senderType>
        <template>Templates/Team_Notice</template>
    </alerts>
    <rules>
        <fullName>Large_Order</fullName>
        <actions>
            <name>Notify_Owner</name>
            <type>Alert</type>
        </actions>
        <active>true</active>
        <criteriaItems>
            <field>Order__c.Amount__c</field>
            <operation>greaterThan</operation>
            <value>100</value>
        </criteriaItems>
        <criteriaItems>
            <field>Order__c.Status__c</field>
            <operation>equals</operation>
            <value>Open</value>
        </criteriaItems>
        <formula>Amount__c + Tax__c</formula>
        <triggerType>onCreateOnly</triggerType>
    </rules>
</Workflow>
"#;

/// Parses `xml`.
pub fn parse(xml: &str) -> Document {
    Document::parse(xml).unwrap_or_else(|error| panic!("{error}\n{xml}"))
}

/// Returns the digests of `xml` read as `descriptor`, panicking with every problem.
pub fn digests_as(xml: &str, descriptor: &'static TypeDescriptor, options: &Options) -> Digests {
    canonical::digest(&parse(xml), descriptor, options).unwrap_or_else(|error| {
        let problems: Vec<String> = error.problems().iter().map(ToString::to_string).collect();
        panic!("{error}\n{}\n{xml}", problems.join("\n"))
    })
}

/// Returns the digests of `xml` read as a workflow.
pub fn workflow(xml: &str) -> Digests {
    digests_as(xml, Workflow::DESCRIPTOR, &Options::new())
}

/// Returns the error of `xml` read as a workflow.
pub fn workflow_error(xml: &str) -> Error {
    match canonical::digest(&parse(xml), Workflow::DESCRIPTOR, &Options::new()) {
        Ok(digests) => panic!("expected problems, got {digests:?}\n{xml}"),
        Err(error) => error,
    }
}

/// Compares `xml` with the workflow `base`.
pub fn against(base: &str, xml: &str) -> Comparison {
    workflow(base).compare(&workflow(xml))
}

/// Compares `xml` with [`WORKFLOW`].
pub fn against_workflow(xml: &str) -> Comparison {
    against(WORKFLOW, xml)
}

/// Returns the retrieved workflow of the `Opportunity` object: one alert, three field updates
/// and two rules.
pub fn retrieved_workflow() -> String {
    fs::read_to_string(fixture_path(
        "retrieved/68.0/workflows/Opportunity.workflow",
    ))
    .expect("the fixture is readable")
}

/// Compares `xml` with [`retrieved_workflow`].
pub fn against_retrieved_workflow(xml: &str) -> Comparison {
    against(&retrieved_workflow(), xml)
}

/// Returns `base` with `from` replaced by `to` once, failing when `from` is not in it.
pub fn edited_from(base: &str, from: &str, to: &str) -> String {
    assert!(base.contains(from), "{from:?} is not in the workflow");
    base.replacen(from, to, 1)
}

/// Returns [`retrieved_workflow`] with `from` replaced by `to` once, failing when `from` is not
/// in it.
pub fn edited_retrieved(from: &str, to: &str) -> String {
    edited_from(&retrieved_workflow(), from, to)
}

/// Returns [`WORKFLOW`] with `from` replaced by `to` once, failing when `from` is not in it.
pub fn edited(from: &str, to: &str) -> String {
    edited_from(WORKFLOW, from, to)
}
