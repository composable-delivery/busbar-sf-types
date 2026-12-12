//! Shuffling the elements of a document never makes it different: a shuffle of fields and of
//! the items of a set is the same, and a shuffle of an unclassified list is the same up to its
//! order.

use super::workflow;
use busbar_sf_types::canonical::Comparison;
use proptest::prelude::*;

/// The fields of one alert, each as written, with the name of the field.
fn alert_fields(name: &str, emails: &[&str]) -> Vec<(&'static str, String)> {
    let mut fields = vec![
        ("fullName", format!("<fullName>{name}</fullName>")),
        (
            "description",
            format!("<description>About {name}</description>"),
        ),
        ("protected", "<protected>false</protected>".to_owned()),
        (
            "recipients",
            "<recipients><type>owner</type></recipients>".to_owned(),
        ),
        (
            "senderType",
            "<senderType>CurrentUser</senderType>".to_owned(),
        ),
        ("template", format!("<template>Templates/{name}</template>")),
    ];
    for email in emails {
        fields.push(("ccEmails", format!("<ccEmails>{email}</ccEmails>")));
    }
    fields
}

const NAMES: [&str; 4] = ["Alpha", "Beta", "Gamma", "Delta"];
const EMAILS: [&str; 3] = ["a@example.com", "b@example.com", "c@example.com"];

/// Writes a workflow of the four alerts, the alerts in `alert_order`, the fields of each in
/// `field_order` (indices taken modulo the number of fields), the emails in `email_order`, and
/// `space` between elements.
fn write(
    alert_order: &[usize],
    field_order: &[usize],
    email_order: &[usize],
    space: &str,
) -> String {
    let emails: Vec<&str> = email_order.iter().map(|&i| EMAILS[i]).collect();
    let mut out = String::from(r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata">"#);
    for &alert in alert_order {
        let fields = alert_fields(NAMES[alert], &emails);
        let mut order: Vec<usize> = (0..fields.len()).collect();
        order.sort_by_key(|&i| field_order.get(i).copied().unwrap_or(i));
        let emails_in_order: Vec<&String> = fields
            .iter()
            .filter(|(name, _)| *name == "ccEmails")
            .map(|(_, text)| text)
            .collect();
        let mut next_email = emails_in_order.into_iter();
        out.push_str(space);
        out.push_str("<alerts>");
        for i in order {
            out.push_str(space);
            let (name, text) = &fields[i];
            if *name == "ccEmails" {
                out.push_str(next_email.next().expect("one email per slot"));
            } else {
                out.push_str(text);
            }
        }
        out.push_str(space);
        out.push_str("</alerts>");
    }
    out.push_str(space);
    out.push_str("</Workflow>");
    out
}

proptest! {
    #[test]
    fn shuffles_are_never_different(
        alert_order in Just((0..4).collect::<Vec<usize>>()).prop_shuffle(),
        field_order in proptest::collection::vec(0_usize..100, 9),
        email_order in Just((0..3).collect::<Vec<usize>>()).prop_shuffle(),
        space in prop::sample::select(vec!["", "\n", "\n    ", "\r\n\t", "<!-- c -->"]),
    ) {
        let reference = workflow(&write(&[0, 1, 2, 3], &[], &[0, 1, 2], "\n"));
        let shuffled = workflow(&write(&alert_order, &field_order, &email_order, space));
        let comparison = reference.compare(&shuffled);
        if email_order == [0, 1, 2] {
            prop_assert_eq!(comparison, Comparison::Same);
        } else {
            prop_assert_eq!(
                comparison,
                Comparison::SameUpToOrder { lists: vec!["Workflow/alerts/ccEmails".into()] }
            );
        }
    }
}
