//! A typed read never panics, and what it reads is written to a document that reads again.

#![no_main]

use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::flows::Flow;
use busbar_sf_types::metadata::objects::CustomObject;
use busbar_sf_types::metadata::permissions::{PermissionSet, Profile};
use busbar_sf_types::traits::XmlSerializable;
use libfuzzer_sys::fuzz_target;

fn read<T: XmlSerializable>(text: &str) {
    let Ok(value) = T::from_metadata_xml(text) else {
        return;
    };
    let written = value.to_metadata_xml().expect("what was read serializes");
    let again = T::from_metadata_xml(&written).expect("what was written reads");
    let rewritten = again.to_metadata_xml().expect("what was read serializes");
    // A carriage return in a text is written as it is and reads as a line feed.
    if !written.contains('\r') {
        assert_eq!(rewritten, written);
    }
}

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    read::<ApexClass>(text);
    read::<CustomObject>(text);
    read::<Flow>(text);
    read::<PermissionSet>(text);
    read::<Profile>(text);
});
