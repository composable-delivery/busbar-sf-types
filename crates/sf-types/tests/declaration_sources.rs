//! What the `declaration-sources` feature adds: the input of the generator that declared a
//! type, a field or an enum value, and the revisions of a field, read through the descriptors
//! of the catalog.
//!
//! The answers are compared with the committed inputs: the versions `package-lock.json`
//! states for the packages, and every entry of `sf-typegen/schema/wsdl-additions.json`. The
//! entries of `sf-typegen/schema/omissions.toml` and `sf-typegen/schema/text-kinds.toml` are
//! compared by the generator's own tests, which read TOML; here each of them that the table states is checked to be one of the cases
//! of [`OmissionBasis`].

use busbar_sf_types::descriptor::{
    catalog, declaration_inputs, Change, DeclarationInput, DeclarationInputKind, DeclarationSource,
    Described, FieldDeclaration, OmissionBasis, TypeDescriptor, TypeKind,
};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::custommetadata::CustomMetadataValue;
use busbar_sf_types::metadata::deploy::DeployOptions;
use busbar_sf_types::metadata::lwc::LightningComponentBundle;
use busbar_sf_types::metadata::objects::CustomField;
use busbar_sf_types::settings::scratch_def::ScratchOrgSettings;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The JSON file `file` of the repository.
fn repository_file(file: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(file);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is JSON: {error}", path.display()))
}

/// The one input of `kind`.
fn the_input(kind: DeclarationInputKind) -> &'static DeclarationInput {
    let mut inputs = declaration_inputs()
        .iter()
        .filter(|input| input.kind() == kind);
    let input = inputs
        .next()
        .unwrap_or_else(|| panic!("an input is {kind:?}"));
    assert!(inputs.next().is_none(), "one input is {kind:?}");
    input
}

/// The one generated type whose Salesforce name is `name`.
fn named(name: &str) -> &'static TypeDescriptor {
    let mut types = catalog().types_named(name);
    let descriptor = types
        .next()
        .unwrap_or_else(|| panic!("{name} is generated"));
    assert!(types.next().is_none(), "{name} names one type");
    descriptor
}

/// The declaration of the field `wire_name` of `descriptor`, which must have the field.
fn field(descriptor: &TypeDescriptor, wire_name: &str) -> FieldDeclaration {
    descriptor
        .field_declaration(wire_name)
        .unwrap_or_else(|| panic!("{}.{wire_name} is a field", descriptor.rust_name()))
}

/// The kind of the input of, and the change of, each revision of `declaration`.
fn revisions(declaration: FieldDeclaration) -> Vec<(DeclarationInputKind, Change)> {
    declaration
        .revised_by()
        .iter()
        .map(|revision| (revision.by().input().kind(), revision.change()))
        .collect()
}

/// Every source the table states for a type of the catalog: of the type, of each field, of
/// each revision and of each declared value.
fn every_source() -> Vec<DeclarationSource> {
    let mut sources = Vec::new();
    for descriptor in catalog().types() {
        sources.push(
            descriptor
                .declared_by()
                .expect("a type of the catalog has a source"),
        );
        for field_descriptor in descriptor.fields() {
            let declaration = field(descriptor, field_descriptor.wire_name());
            sources.push(declaration.declared_by());
            sources.extend(declaration.revised_by().iter().map(|r| r.by()));
        }
        for value in descriptor.declared_values() {
            sources.push(
                descriptor
                    .value_declared_by(value)
                    .expect("a declared value has a source"),
            );
        }
    }
    sources
}

#[test]
fn the_inputs_are_the_packages_with_their_locked_versions_the_directory_the_three_files_and_the_generator(
) {
    let lock = repository_file("package-lock.json");
    let locked = |name: &str| {
        lock["packages"][format!("node_modules/{name}")]["version"]
            .as_str()
            .unwrap_or_else(|| panic!("the lock file states a version of {name}"))
            .to_owned()
    };
    let inputs: Vec<(DeclarationInputKind, &str, Option<&str>)> = declaration_inputs()
        .iter()
        .map(|input| (input.kind(), input.name(), input.version()))
        .collect();
    let types = locked("@salesforce/types");
    let packaging = locked("@salesforce/packaging");
    assert_eq!(
        inputs,
        [
            (
                DeclarationInputKind::Package,
                "@salesforce/types",
                Some(types.as_str())
            ),
            (
                DeclarationInputKind::Package,
                "@salesforce/packaging",
                Some(packaging.as_str())
            ),
            (
                DeclarationInputKind::DeclarationDirectory,
                "sf-typegen/declarations",
                None
            ),
            (
                DeclarationInputKind::WsdlAdditions,
                "sf-typegen/schema/wsdl-additions.json",
                None
            ),
            (
                DeclarationInputKind::Omissions,
                "sf-typegen/schema/omissions.toml",
                None
            ),
            (
                DeclarationInputKind::TextKinds,
                "sf-typegen/schema/text-kinds.toml",
                None
            ),
            (DeclarationInputKind::Generator, "sf-typegen", None),
        ]
    );
    // Every input but a package is in the repository under the name the table states. The
    // packages are compared with the lock file above, and need not be installed.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for input in declaration_inputs() {
        let named = root.join(input.name());
        match input.kind() {
            DeclarationInputKind::Package => {}
            DeclarationInputKind::DeclarationDirectory => {
                assert!(named.is_dir(), "{}", input.name());
            }
            DeclarationInputKind::WsdlAdditions
            | DeclarationInputKind::Omissions
            | DeclarationInputKind::TextKinds => {
                assert!(named.is_file(), "{}", input.name());
            }
            DeclarationInputKind::Generator => {
                let manifest = std::fs::read_to_string(named.join("Cargo.toml"))
                    .unwrap_or_else(|e| panic!("the manifest of {}: {e}", input.name()));
                assert!(
                    manifest.contains(&format!("name = \"{}\"", input.name())),
                    "{}",
                    input.name()
                );
            }
            other => panic!("{other:?} is no kind this test knows"),
        }
    }
}

#[test]
fn a_source_is_one_of_the_inputs_and_only_an_omission_states_what_it_rests_on() {
    let sources = every_source();
    let mut kinds = BTreeSet::new();
    for source in &sources {
        assert!(
            declaration_inputs()
                .iter()
                .any(|input| std::ptr::eq(input, source.input())),
            "{source:?}"
        );
        let is_omission = source.input().kind() == DeclarationInputKind::Omissions;
        match source.omission_basis() {
            None => assert!(!is_omission, "{source:?}"),
            Some(OmissionBasis::Retrieve) => assert!(is_omission, "{source:?}"),
            Some(OmissionBasis::EvidenceUrl(url) | OmissionBasis::ReferenceUrl(url)) => {
                assert!(is_omission, "{source:?}");
                assert!(
                    url.starts_with("https://") && !url.contains(char::is_whitespace),
                    "{url}"
                );
            }
            Some(other) => panic!("{other:?} is no case this test knows"),
        }
        kinds.insert(format!("{:?}", source.input().kind()));
    }
    // Every kind of input declared or revised something.
    assert_eq!(
        kinds.into_iter().collect::<Vec<_>>(),
        [
            "DeclarationDirectory",
            "Generator",
            "Omissions",
            "Package",
            "TextKinds",
            "WsdlAdditions"
        ]
    );
}

#[test]
fn every_entry_of_the_additions_file_is_stated_as_the_additions() {
    let additions = repository_file("sf-typegen/schema/wsdl-additions.json");
    let by_additions = the_input(DeclarationInputKind::WsdlAdditions);
    let object = |key: &str| {
        additions[key]
            .as_object()
            .unwrap_or_else(|| panic!("{key} is an object"))
    };
    let is_additions = |source: DeclarationSource| std::ptr::eq(source.input(), by_additions);
    for name in object("types").keys() {
        assert!(
            is_additions(named(name).declared_by().expect("a source")),
            "{name}"
        );
    }
    // An enumeration of the additions is one no package declares, or one a package declares
    // as a string with no values: the additions state every value of both.
    let (mut added_enums, mut enums_of_a_package) = (0_usize, 0_usize);
    for (name, values) in object("enums") {
        let added = named(name);
        let by = added.declared_by().expect("a source");
        if is_additions(by) {
            added_enums += 1;
        } else {
            assert_eq!(by.input().kind(), DeclarationInputKind::Package, "{name}");
            enums_of_a_package += 1;
        }
        let values: Vec<&str> = values
            .as_array()
            .expect("the values of an enumeration")
            .iter()
            .map(|value| value.as_str().expect("a value is a string"))
            .collect();
        for value in &values {
            let source = added.value_declared_by(value);
            assert!(source.is_some_and(is_additions), "{name}: {value}");
        }
        // The additions state the values in the order of the schema; the descriptor sorts
        // them.
        let stated: BTreeSet<&str> = values.into_iter().collect();
        let declared: BTreeSet<&str> = added
            .declared_values()
            .iter()
            .copied()
            .filter(|value| added.value_declared_by(value).is_some_and(is_additions))
            .collect();
        assert_eq!(declared, stated, "{name}");
    }
    assert!(added_enums > 0, "the additions add enumerations");
    assert!(
        enums_of_a_package > 0,
        "the additions state the values of an enumeration a package declares as a string"
    );
    let mut added_fields = 0_usize;
    for (name, elements) in object("elements") {
        for element in elements.as_array().expect("the elements of a type") {
            let element = element["name"].as_str().expect("an element has a name");
            assert!(
                is_additions(field(named(name), element).declared_by()),
                "{name}.{element}"
            );
            added_fields += 1;
        }
    }
    assert!(added_fields > 0, "the additions add elements");
    for (name, values) in object("enum_values") {
        for value in values.as_array().expect("the values of an enumeration") {
            let value = value.as_str().expect("a value is a string");
            let source = named(name).value_declared_by(value);
            assert!(source.is_some_and(is_additions), "{name}: {value}");
        }
    }
    let revised = |name: &str, element: &str, change: Change| {
        field(named(name), element)
            .revised_by()
            .iter()
            .any(|revision| is_additions(revision.by()) && revision.change() == change)
    };
    for (name, numbers) in object("numbers") {
        for element in numbers.as_object().expect("the numbers of a type").keys() {
            assert!(
                revised(name, element, Change::NumericKind),
                "{name}.{element}"
            );
        }
    }
    for (name, lists) in object("lists") {
        for element in lists.as_array().expect("the lists of a type") {
            let element = element.as_str().expect("an element name");
            assert!(revised(name, element, Change::List), "{name}.{element}");
        }
    }
}

#[test]
fn a_field_has_the_text_kind_revision_exactly_when_it_has_a_text_kind() {
    let by_text_kinds = the_input(DeclarationInputKind::TextKinds);
    let mut revised = 0_usize;
    for descriptor in catalog().types() {
        for field_descriptor in descriptor.fields() {
            let name = field_descriptor.wire_name();
            let by: Vec<DeclarationSource> = field(descriptor, name)
                .revised_by()
                .iter()
                .filter(|revision| revision.change() == Change::TextKind)
                .map(|revision| revision.by())
                .collect();
            let expected = usize::from(field_descriptor.text_kind().is_some());
            assert_eq!(by.len(), expected, "{}.{name}", descriptor.rust_name());
            assert!(
                by.iter()
                    .all(|source| std::ptr::eq(source.input(), by_text_kinds)),
                "{}.{name}",
                descriptor.rust_name()
            );
            revised += by.len();
        }
    }
    assert!(revised > 0, "the text kinds revise fields");
}

#[test]
fn a_package_type_names_its_package_and_a_revised_field_names_each_revision() {
    let types = declaration_inputs()
        .iter()
        .find(|input| input.name() == "@salesforce/types")
        .expect("the generator reads @salesforce/types");
    let apex_class = ApexClass::DESCRIPTOR;
    let source = apex_class.declared_by().expect("a source");
    assert!(std::ptr::eq(source.input(), types));
    assert_eq!(source.omission_basis(), None);

    // A field no entry names is as its type's package declared it.
    let name = field(apex_class, "fullName");
    assert_eq!(name.declared_by(), source);
    assert_eq!(name.revised_by(), []);

    // The package declares `length` as a number; the additions state its kind.
    let length = field(CustomField::DESCRIPTOR, "length");
    assert!(std::ptr::eq(length.declared_by().input(), types));
    assert_eq!(
        revisions(length),
        [(DeclarationInputKind::WsdlAdditions, Change::NumericKind)]
    );

    // An entry of the omissions corrects `status`, citing a file by its URL.
    let status = field(apex_class, "status");
    assert!(std::ptr::eq(status.declared_by().input(), types));
    assert_eq!(
        revisions(status),
        [(DeclarationInputKind::Omissions, Change::Corrected)]
    );
    assert!(matches!(
        status.revised_by()[0].by().omission_basis(),
        Some(OmissionBasis::EvidenceUrl(_))
    ));

    // The correction of an argument of an API call cites a reference.
    let test_level = field(DeployOptions::DESCRIPTOR, "testLevel");
    assert!(matches!(
        test_level.revised_by()[0].by().omission_basis(),
        Some(OmissionBasis::ReferenceUrl(_))
    ));

    // The generator makes the `any` of `CustomMetadataValue.value` an `XsiValue`.
    assert_eq!(
        revisions(field(CustomMetadataValue::DESCRIPTOR, "value")),
        [(DeclarationInputKind::Generator, Change::XsiValue)]
    );
}

#[test]
fn an_attribute_an_enum_value_and_the_settings_container_name_their_inputs() {
    // The omissions declare the attribute `fqn`, which a retrieved document holds.
    let fqn = field(LightningComponentBundle::DESCRIPTOR, "@fqn");
    assert_eq!(
        fqn.declared_by().input().kind(),
        DeclarationInputKind::Omissions
    );
    assert_eq!(
        fqn.declared_by().omission_basis(),
        Some(OmissionBasis::Retrieve)
    );
    assert_eq!(
        LightningComponentBundle::DESCRIPTOR.field_declaration("fqn"),
        None
    );

    // A package declares the enum, and the omissions one value of it.
    let overrides = named("ActionOverrideType");
    assert_eq!(
        overrides.declared_by().map(|source| source.input().kind()),
        Some(DeclarationInputKind::Package)
    );
    assert_eq!(
        overrides
            .value_declared_by("lightningcomponent")
            .map(|source| source.input().kind()),
        Some(DeclarationInputKind::Omissions)
    );
    assert_eq!(
        overrides.value_declared_by("Flexipage"),
        overrides.declared_by()
    );

    let settings = ScratchOrgSettings::DESCRIPTOR
        .declared_by()
        .expect("a source");
    assert!(std::ptr::eq(
        settings.input(),
        the_input(DeclarationInputKind::Generator)
    ));
}

#[test]
fn what_is_not_a_field_a_value_or_a_generated_type_has_no_declaration() {
    let apex_class = ApexClass::DESCRIPTOR;
    assert_eq!(apex_class.field_declaration("noSuchField"), None);
    // A struct has no declared value, and an enum no field.
    assert_eq!(apex_class.value_declared_by("Active"), None);
    let overrides = named("ActionOverrideType");
    assert_eq!(overrides.value_declared_by("noSuchValue"), None);
    assert_eq!(overrides.field_declaration("Flexipage"), None);

    static HAND_BUILT: TypeDescriptor = TypeDescriptor::new(
        "Widget",
        Some("Widget"),
        TypeKind::MetadataComponent,
        "tests",
        "tests",
    )
    .with_declared_values(&["A"]);
    assert_eq!(HAND_BUILT.declared_by(), None);
    assert_eq!(HAND_BUILT.value_declared_by("A"), None);
}

#[test]
fn a_source_serializes_with_its_input() {
    let source = ApexClass::DESCRIPTOR.declared_by().expect("a source");
    let version = source.input().version().expect("the package has a version");
    assert_eq!(
        serde_json::to_value(source).expect("a source serializes"),
        serde_json::json!({
            "input": { "kind": "package", "name": "@salesforce/types", "version": version },
            "omission_basis": null,
        })
    );
    let fqn = field(LightningComponentBundle::DESCRIPTOR, "@fqn");
    assert_eq!(
        serde_json::to_value(fqn).expect("a field declaration serializes"),
        serde_json::json!({
            "declared_by": {
                "input": {
                    "kind": "omissions",
                    "name": "sf-typegen/schema/omissions.toml",
                    "version": null,
                },
                "omission_basis": "retrieve",
            },
            "revised_by": [],
        })
    );
}
