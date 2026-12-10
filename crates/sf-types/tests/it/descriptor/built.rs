//! A [`TypeDescriptor`] built outside the crate with [`TypeDescriptor::new`] and its `with_`
//! functions.

use busbar_sf_types::descriptor::{TypeDescriptor, TypeKind};

/// A `static` is evaluated at compile time, so this one compiling shows that a settings
/// descriptor passes the assertion of `with_settings_member` there.
static WIDGET_SETTINGS_DESCRIPTOR: TypeDescriptor = of_kind(TypeKind::Settings)
    .with_registry_type_name("Settings")
    .with_settings_member("Widget");

const fn of_kind(kind: TypeKind) -> TypeDescriptor {
    TypeDescriptor::new(
        "WidgetSettings",
        Some("WidgetSettings"),
        kind,
        "tests::widget",
        "widget",
    )
}

#[test]
fn a_settings_descriptor_is_given_a_member() {
    assert_eq!(WIDGET_SETTINGS_DESCRIPTOR.settings_member(), Some("Widget"));
    assert_eq!(
        WIDGET_SETTINGS_DESCRIPTOR.registry_type_name(),
        Some("Settings")
    );
}

#[test]
fn a_descriptor_starts_without_a_member_and_the_registry_type_does_not_set_one() {
    let component = of_kind(TypeKind::MetadataComponent).with_registry_type_name("WidgetSettings");
    assert_eq!(component.settings_member(), None);
    assert_eq!(of_kind(TypeKind::Settings).settings_member(), None);
}

#[test]
#[should_panic(expected = "only a settings type has a member")]
fn a_descriptor_of_another_kind_is_refused_a_member() {
    let _ = of_kind(TypeKind::MetadataComponent).with_settings_member("Widget");
}
