//! The checks of a document against its type, and the registry's reader of child components,
//! never panic. The checks refuse what the tree refuses.

#![no_main]

use busbar_sf_types::descriptor::{
    nil_required_elements, undeclared_elements, undeclared_values, Described,
};
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::flows::Flow;
use busbar_sf_types::metadata::objects::CustomObject;
use busbar_sf_types::metadata::permissions::Profile;
use busbar_sf_types::registry::{self, child_components};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let parsed = Document::parse(text).is_ok();
    for descriptor in [
        CustomObject::DESCRIPTOR,
        Flow::DESCRIPTOR,
        Profile::DESCRIPTOR,
    ] {
        let elements = undeclared_elements(descriptor, text);
        let values = undeclared_values(descriptor, text);
        let nil = nil_required_elements(descriptor, text);
        if !parsed {
            assert!(elements.is_err() && values.is_err() && nil.is_err());
        }
    }
    for name in ["CustomObject", "Workflow", "CustomLabels"] {
        let parent = registry::type_named(name).expect("registered");
        let _ = child_components(parent, text);
    }
});
