use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::ApexTestSuite;

fn main() {
    let test_suite = ApexTestSuite {
        full_name: None,
        test_class_name: vec![],
    };

    let xml = test_suite.to_metadata_xml().expect("Failed to serialize");
    println!("Generated XML:");
    println!("{}", xml);
}
