//! Find which input of the generator declared a type, a field or an enum value, and list the
//! fields of a type that are not as a Salesforce package declared them.
//!
//! ```sh
//! cargo run -p busbar-sf-types --example declaration_sources --features declaration-sources,apex,custommetadata,lwc,objects
//! ```
//!
//! Limits:
//!
//! - A source says which input the generator read. It does not say that an org accepts the
//!   field or value, and it is not a mark of quality.
//! - The crate holds the name of each input, the version of each npm package and the basis an
//!   omission states. It holds no text of the inputs and no history across releases.
//! - A revision says what kind of change was made, not what the field was before.

use busbar_sf_types::descriptor::Described;
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::custommetadata::CustomMetadataValue;
use busbar_sf_types::metadata::lwc::LightningComponentBundle;

// region: departures
/// Names an input, with the version of a package or what an entry of the omissions rests on.
fn cite(source: busbar_sf_types::descriptor::DeclarationSource) -> String {
    use busbar_sf_types::descriptor::OmissionBasis;

    let input = source.input();
    let mut cited = input.name().to_owned();
    if let Some(version) = input.version() {
        cited = format!("{cited} {version}");
    }
    match source.omission_basis() {
        Some(OmissionBasis::EvidenceUrl(url) | OmissionBasis::ReferenceUrl(url)) => {
            format!("{cited} ({url})")
        }
        Some(OmissionBasis::Retrieve) => format!("{cited} (a retrieved document)"),
        // `OmissionBasis` is `#[non_exhaustive]`.
        _ => cited,
    }
}

/// Returns a line for each field of `descriptor` that another input than a package declared,
/// or that an input revised.
fn departures(descriptor: &busbar_sf_types::descriptor::TypeDescriptor) -> Vec<String> {
    use busbar_sf_types::descriptor::DeclarationInputKind;

    let mut lines = Vec::new();
    for field in descriptor.fields() {
        let name = field.wire_name();
        let Some(declaration) = descriptor.field_declaration(name) else {
            continue;
        };
        let mut history = Vec::new();
        if declaration.declared_by().input().kind() != DeclarationInputKind::Package {
            history.push(format!("declared by {}", cite(declaration.declared_by())));
        }
        for revision in declaration.revised_by() {
            let by = cite(revision.by());
            history.push(format!("{:?} by {by}", revision.change()));
        }
        if !history.is_empty() {
            lines.push(format!("{name}: {}", history.join("; ")));
        }
    }
    lines
}
// endregion

fn inputs() {
    // region: inputs
    use busbar_sf_types::descriptor::{declaration_inputs, DeclarationInputKind};

    // A package has a version. The other inputs are files of the generator's repository.
    for input in declaration_inputs() {
        let is_package = input.kind() == DeclarationInputKind::Package;
        assert_eq!(input.version().is_some(), is_package, "{}", input.name());
    }
    let packages: Vec<&str> = declaration_inputs()
        .iter()
        .filter(|input| input.kind() == DeclarationInputKind::Package)
        .map(|input| input.name())
        .collect();
    assert_eq!(packages, ["@salesforce/types", "@salesforce/packaging"]);
    // endregion
}

fn one_field() {
    // region: one-field
    use busbar_sf_types::descriptor::{Change, DeclarationInputKind, Described};
    use busbar_sf_types::metadata::objects::CustomField;

    let custom_field = CustomField::DESCRIPTOR;
    let declared = custom_field.declared_by().expect("a generated type");
    assert_eq!(declared.input().name(), "@salesforce/types");

    // The package declares `length` as a number. The WSDL additions say which kind.
    let length = custom_field
        .field_declaration("length")
        .expect("CustomField has the field");
    assert_eq!(length.declared_by(), declared);
    let [revision] = length.revised_by() else {
        panic!("one revision was expected, not {:?}", length.revised_by());
    };
    assert_eq!(revision.change(), Change::NumericKind);
    assert_eq!(
        revision.by().input().kind(),
        DeclarationInputKind::WsdlAdditions
    );

    // No field, no declaration.
    assert_eq!(custom_field.field_declaration("noSuchField"), None);
    // endregion
}

fn one_value() {
    // region: one-value
    use busbar_sf_types::descriptor::{catalog, DeclarationInputKind};

    let overrides = catalog()
        .types_named("ActionOverrideType")
        .next()
        .expect("an enum of the default feature");
    let kind_of = |value| {
        let source = overrides.value_declared_by(value)?;
        Some(source.input().kind())
    };
    // A package declares `Flexipage`; only the omissions file declares `lightningcomponent`.
    assert_eq!(kind_of("Flexipage"), Some(DeclarationInputKind::Package));
    assert_eq!(
        kind_of("lightningcomponent"),
        Some(DeclarationInputKind::Omissions)
    );
    assert_eq!(kind_of("noSuchValue"), None);
    // endregion
}

fn main() {
    inputs();
    one_field();
    one_value();

    // Two fields of ApexClass are not as the package declared them.
    let apex_class = departures(ApexClass::DESCRIPTOR);
    let [api_version, status] = apex_class.as_slice() else {
        panic!("two departures were expected, not {apex_class:?}");
    };
    assert_eq!(
        api_version,
        "apiVersion: NumericKind by sf-typegen/schema/wsdl-additions.json"
    );
    assert!(
        status.starts_with("status: Corrected by sf-typegen/schema/omissions.toml (https://"),
        "{status}"
    );

    // The generator itself made the `any` of this field an `XsiValue`.
    assert_eq!(
        departures(CustomMetadataValue::DESCRIPTOR),
        ["value: XsiValue by sf-typegen"]
    );

    // No package declares the attribute `fqn`; a retrieved document holds it.
    let bundle = departures(LightningComponentBundle::DESCRIPTOR);
    let fqn = "@fqn: declared by sf-typegen/schema/omissions.toml (a retrieved document)";
    assert!(bundle.iter().any(|line| line == fqn), "{bundle:?}");

    for line in apex_class.iter().chain(&bundle) {
        println!("{line}");
    }
}
