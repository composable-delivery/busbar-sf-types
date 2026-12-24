//! Parsing by type name never panics, and what it parses is written to a document that parses
//! again. The input is the type's name, a line feed, and the document.

#![no_main]

use busbar_sf_types::dyn_component::parse_component;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Some((name, xml)) = text.split_once('\n') else {
        return;
    };
    let Ok(component) = parse_component(name, xml) else {
        return;
    };
    let written = component
        .erased_to_metadata_xml()
        .expect("what was parsed serializes");
    parse_component(name, &written).expect("what was written parses");
});
