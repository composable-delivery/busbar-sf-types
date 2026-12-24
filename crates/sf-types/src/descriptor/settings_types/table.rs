//! The macro that defines the static of the generated `settings_table` module.

/// Defines the static of the generated `settings_table` module: `SETTINGS`, every generated
/// settings type, sorted by name as the lookup by binary search needs.
///
/// A type is its name, followed by the path of its module when that is not `default_module`.
/// A name that does not end in `Settings` does not compile.
macro_rules! settings_statics {
    (
        default_module $default:literal
        types { $($name:literal $($module:literal)?,)* }
    ) => {
        pub(crate) static SETTINGS: &[$crate::descriptor::SettingsListing] = &[$(
            $crate::descriptor::settings_statics!(@listing $default $name $($module)?)
        ),*];
    };
    (@listing $default:literal $name:literal) => {
        $crate::descriptor::SettingsListing::new($name, $default)
    };
    (@listing $default:literal $name:literal $module:literal) => {
        $crate::descriptor::SettingsListing::new($name, $module)
    };
}
pub(crate) use settings_statics;
