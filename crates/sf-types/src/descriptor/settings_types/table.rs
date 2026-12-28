//! The macro that defines the static of the generated `settings_table` module.

/// Defines the static of the generated `settings_table` module: `SETTINGS`, every generated
/// settings type, sorted by name as the lookup by binary search needs.
///
/// A type is its name, followed by the path of its module and the Cargo feature that compiles
/// the module when the module is not `default_module`, whose feature is `default_feature`. A
/// table of no type states neither. A name that does not end in `Settings` does not compile.
macro_rules! settings_statics {
    (
        types {}
    ) => {
        pub(crate) static SETTINGS: &[$crate::descriptor::SettingsListing] = &[];
    };
    (
        default_module $default_module:literal
        default_feature $default_feature:literal
        types { $($name:literal $($module:literal $feature:literal)?,)* }
    ) => {
        pub(crate) static SETTINGS: &[$crate::descriptor::SettingsListing] = &[$(
            $crate::descriptor::settings_statics!(
                @listing $default_module $default_feature $name $($module $feature)?
            )
        ),*];
    };
    (@listing $default_module:literal $default_feature:literal $name:literal) => {
        $crate::descriptor::SettingsListing::new($name, $default_module, $default_feature)
    };
    (
        @listing $default_module:literal $default_feature:literal $name:literal
        $module:literal $feature:literal
    ) => {
        $crate::descriptor::SettingsListing::new($name, $module, $feature)
    };
}
pub(crate) use settings_statics;
