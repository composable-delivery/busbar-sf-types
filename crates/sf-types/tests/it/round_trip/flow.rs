use crate::documents;
use crate::json::round_trip;
use busbar_sf_types::InvocableActionType;
use busbar_sf_types::RecordTriggerType;
use busbar_sf_types::{Flow, FlowActionCall, FlowStart};

#[test]
fn flow_round_trips_with_typed_trigger_action_type_and_node_location() {
    let flow: Flow = round_trip(&documents::flow());
    let full_name: Option<String> = flow.full_name.clone();
    let start: &FlowStart = flow.start.as_ref().expect("the document has a start");
    let trigger: Option<RecordTriggerType> = start.record_trigger_type.clone();
    let location_x: f64 = start.location_x;
    let call: &FlowActionCall = &flow.action_calls[0];
    let action: Option<InvocableActionType> = call.action_type.clone();
    assert_eq!(full_name.as_deref(), Some("Order_Created"));
    assert_eq!(trigger, Some(RecordTriggerType::Create));
    assert_eq!(location_x, 50.0);
    assert_eq!(action, Some(InvocableActionType::ChatterPost));
}
