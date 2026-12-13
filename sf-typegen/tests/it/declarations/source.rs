//! [`PackageName`] follows npm's naming rules.

use sf_typegen::declarations::{PackageName, PackageNameError};

#[test]
fn scoped_and_unscoped_npm_names_are_package_names() {
    for name in [
        "@salesforce/types",
        "@salesforce/packaging",
        "fixture",
        "jsforce-node",
    ] {
        assert_eq!(
            PackageName::new(name).map(|p| p.as_str().to_owned()),
            Ok(name.to_owned())
        );
    }
}

#[test]
fn upper_case_spaces_and_empty_text_are_not_package_names() {
    for name in ["@Salesforce/types", "my package", "", "@scope/", "@/types"] {
        assert_eq!(
            PackageName::new(name),
            Err(PackageNameError {
                name: name.to_owned()
            }),
            "{name:?}"
        );
    }
}

#[test]
fn package_name_reads_through_from_str_and_try_from_string() {
    let parsed: Result<PackageName, _> = "@salesforce/types".parse();
    let converted = PackageName::try_from("@salesforce/types".to_owned());
    assert_eq!(parsed, converted);
    assert!(parsed.is_ok());
}
