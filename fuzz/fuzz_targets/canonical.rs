//! The canonical form never panics, is the same however often it is made, and is there for a
//! document exactly when its digests are.

#![no_main]

use busbar_sf_types::canonical::{self, Options};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::flows::Flow;
use busbar_sf_types::metadata::objects::CustomObject;
use busbar_sf_types::metadata::permissions::{PermissionSet, Profile};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(document) = Document::parse(text) else {
        return;
    };
    let options = Options::default();
    for descriptor in [
        ApexClass::DESCRIPTOR,
        CustomObject::DESCRIPTOR,
        Flow::DESCRIPTOR,
        PermissionSet::DESCRIPTOR,
        Profile::DESCRIPTOR,
    ] {
        let digests = canonical::digest(&document, descriptor, &options);
        let form = canonical::write(&document, descriptor, &options);
        assert_eq!(digests.is_ok(), form.is_ok());
        assert_eq!(digests, canonical::digest(&document, descriptor, &options));
        assert_eq!(form, canonical::write(&document, descriptor, &options));
    }
    let _ = canonical::digest_children(&document, CustomObject::DESCRIPTOR, "fields", &options);
});
