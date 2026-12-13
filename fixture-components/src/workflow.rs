//! The workflow of `Built_Record__c`: two email alerts, a field update and a rule.

use busbar_sf_types::common::{
    FilterItem, FilterOperation, WorkflowActionReference, WorkflowActionType,
};
use busbar_sf_types::metadata::automation::{
    ActionEmailRecipientTypes, ActionEmailSenderType, FieldUpdateOperation, Workflow,
    WorkflowAlert, WorkflowEmailRecipient, WorkflowFieldUpdate, WorkflowRule, WorkflowTriggerTypes,
};

use crate::objects::{AMOUNT_FIELD, COUNT_FIELD, RECORD_OBJECT_MEMBER};

/// The member name of the workflow, which is the name of the object it belongs to.
pub const WORKFLOW_MEMBER: &str = RECORD_OBJECT_MEMBER;

/// The email template, in a folder, that both alerts send.
const TEMPLATE: &str = "NPSP_Email_Templates/NPSP_Opportunity_Acknowledgment";

/// The name of the rule.
const RULE_NAME: &str = "Built Amount Rule";

/// The API name of the first alert.
const FIRST_ALERT: &str = "Built_First_Alert";

/// The API name of the second alert.
const SECOND_ALERT: &str = "Built_Second_Alert";

/// The API name of the field update.
const FIELD_UPDATE: &str = "Built_Set_Count";

/// Returns an alert that the current user sends from the template to the record's owner.
fn alert(full_name: &str, description: &str, cc_emails: &[&str]) -> WorkflowAlert {
    WorkflowAlert::new(description)
        .with_protected(false)
        .with_full_name(full_name)
        .with_cc_emails(cc_emails.iter().copied())
        .with_recipients([WorkflowEmailRecipient::new(
            ActionEmailRecipientTypes::Owner,
        )])
        .with_sender_type(ActionEmailSenderType::CurrentUser)
        .with_template(TEMPLATE)
}

/// Returns the workflow of `Built_Record__c`.
///
/// The directory deploys only to an org that already holds the email template both alerts
/// send, as the org of the `sf-metadata-fixtures` repository does.
#[must_use]
pub fn built_workflow() -> Workflow {
    Workflow::new()
        .with_alerts([
            alert(
                FIRST_ALERT,
                "Built first alert",
                &["first@example.com", "second@example.com"],
            ),
            alert(SECOND_ALERT, "Built second alert", &[]),
        ])
        .with_field_updates([WorkflowFieldUpdate::new(
            COUNT_FIELD,
            "Built Set Count",
            FieldUpdateOperation::Literal,
        )
        .with_notify_assignee(false)
        .with_protected(false)
        .with_full_name(FIELD_UPDATE)
        .with_literal_value("1")])
        .with_rules([
            WorkflowRule::new(WorkflowTriggerTypes::OnCreateOrTriggeringUpdate)
                .with_active(true)
                .with_full_name(RULE_NAME)
                .with_actions([
                    WorkflowActionReference::new(FIRST_ALERT, WorkflowActionType::Alert),
                    WorkflowActionReference::new(FIELD_UPDATE, WorkflowActionType::FieldUpdate),
                ])
                .with_criteria_items([FilterItem::new(
                    format!("{RECORD_OBJECT_MEMBER}.{AMOUNT_FIELD}"),
                    FilterOperation::GreaterThan,
                )
                .with_value("100")]),
        ])
}
