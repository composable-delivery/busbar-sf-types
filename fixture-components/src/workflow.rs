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
    WorkflowAlert {
        full_name: Some(full_name.to_owned()),
        cc_emails: cc_emails.iter().map(|email| (*email).to_owned()).collect(),
        description: description.to_owned(),
        protected: false,
        recipients: vec![WorkflowEmailRecipient {
            r#type: ActionEmailRecipientTypes::Owner,
            ..WorkflowEmailRecipient::default()
        }],
        sender_type: Some(ActionEmailSenderType::CurrentUser),
        template: Some(TEMPLATE.to_owned()),
        ..WorkflowAlert::default()
    }
}

/// Returns the workflow of `Built_Record__c`.
///
/// The directory deploys only to an org that already holds the email template both alerts
/// send, as the org of the `sf-metadata-fixtures` repository does.
#[must_use]
pub fn built_workflow() -> Workflow {
    Workflow {
        alerts: vec![
            alert(
                FIRST_ALERT,
                "Built first alert",
                &["first@example.com", "second@example.com"],
            ),
            alert(SECOND_ALERT, "Built second alert", &[]),
        ],
        field_updates: vec![WorkflowFieldUpdate {
            full_name: Some(FIELD_UPDATE.to_owned()),
            field: COUNT_FIELD.to_owned(),
            literal_value: Some("1".to_owned()),
            name: "Built Set Count".to_owned(),
            notify_assignee: false,
            operation: FieldUpdateOperation::Literal,
            protected: false,
            ..WorkflowFieldUpdate::default()
        }],
        rules: vec![WorkflowRule {
            full_name: Some(RULE_NAME.to_owned()),
            actions: vec![
                WorkflowActionReference {
                    name: FIRST_ALERT.to_owned(),
                    r#type: WorkflowActionType::Alert,
                },
                WorkflowActionReference {
                    name: FIELD_UPDATE.to_owned(),
                    r#type: WorkflowActionType::FieldUpdate,
                },
            ],
            active: true,
            criteria_items: vec![FilterItem {
                field: format!("{RECORD_OBJECT_MEMBER}.{AMOUNT_FIELD}"),
                operation: FilterOperation::GreaterThan,
                value: Some("100".to_owned()),
                ..FilterItem::default()
            }],
            trigger_type: WorkflowTriggerTypes::OnCreateOrTriggeringUpdate,
            ..WorkflowRule::default()
        }],
        ..Workflow::default()
    }
}
