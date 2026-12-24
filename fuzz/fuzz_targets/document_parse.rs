//! A text that `Document::parse` accepts is written back byte for byte.

#![no_main]

use busbar_sf_types::document::Document;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(document) = Document::parse(text) else {
        return;
    };
    let written = document.to_xml();
    assert_eq!(written, text);
    assert_eq!(Document::parse(&written).as_ref(), Ok(&document));
    // The root's name is text of the document.
    assert!(!document.root_name().is_empty());
    assert!(text.contains(document.root_name()));
});
