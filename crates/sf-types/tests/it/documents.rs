//! Metadata documents in the JSON shape of the Metadata API, each with a full name.
//!
//! Each sets a field of every kind that the committed crate types as `serde_json::Value`, and
//! every required member of the types it uses, so a faithful struct serializes it back unchanged.

use serde_json::{json, Value};

/// A custom object with an enum-typed sharing model and deployment status, a list of
/// profile search layouts, and a custom field whose `type` is a `FieldType`.
pub fn custom_object() -> Value {
    json!({
        "fullName": "Order__c",
        "label": "Order",
        "pluralLabel": "Orders",
        "sharingModel": "ReadWrite",
        "deploymentStatus": "Deployed",
        "profileSearchLayouts": [{ "fields": ["NAME"], "profileName": "Admin" }],
        "fields": [{ "fullName": "Tier__c", "label": "Tier", "type": "Picklist" }]
    })
}

/// A permission set with one tab setting.
pub fn permission_set() -> Value {
    json!({
        "fullName": "Order_Manager",
        "label": "Order Manager",
        "tabSettings": [{ "tab": "Order__c", "visibility": "Visible" }]
    })
}

/// A record-triggered flow whose start has a `RecordTriggerType` and whose action call has an
/// `InvocableActionType`, both nodes with the location their `FlowNode` base requires.
pub fn flow() -> Value {
    json!({
        "fullName": "Order_Created",
        "label": "Order Created",
        "start": {
            "locationX": 50.0,
            "locationY": 0.0,
            "object": "Order__c",
            "recordTriggerType": "Create"
        },
        "actionCalls": [{
            "name": "Notify",
            "label": "Notify",
            "locationX": 176.0,
            "locationY": 158.0,
            "actionName": "chatterPost",
            "actionType": "chatterPost"
        }]
    })
}

/// A profile with a tab visibility (`TabVisibility`) and a login flow (`LoginFlow`).
pub fn profile() -> Value {
    json!({
        "fullName": "Order Clerk",
        "custom": true,
        "tabVisibilities": [{ "tab": "Order__c", "visibility": "DefaultOn" }],
        "loginFlows": [{
            "flow": "Verify_Device",
            "flowType": "UI",
            "friendlyName": "Verify device",
            "uiLoginFlowType": "VisualWorkflow"
        }]
    })
}

/// An Apex class with content (from `MetadataWithContent`) and a package version.
pub fn apex_class() -> Value {
    json!({
        "fullName": "OrderService",
        "content": "cHVibGljIGNsYXNzIE9yZGVyU2VydmljZSB7fQ==",
        "apiVersion": 62.0,
        "status": "Active",
        "packageVersions": [{ "majorNumber": 1.0, "minorNumber": 2.0, "namespace": "acme" }]
    })
}

/// The `fullName` of a document.
pub fn full_name(document: &Value) -> &str {
    document["fullName"]
        .as_str()
        .expect("every document has a fullName")
}
