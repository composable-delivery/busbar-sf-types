//! [`SECRET_FIELDS`]: the fields of declared types whose values grant access, which the
//! generated `Debug` of their struct never writes.
//!
//! The records of the `sobjects` module have their own list,
//! [`SECRET_FIELDS`](crate::sobjects::SECRET_FIELDS), and hold a secret as a
//! `secrecy::SecretString`. A declared type keeps the field type its declaration gives, so
//! that it still serializes to the document or request it stands for.

/// The generated struct and the wire name of each secret field.
const SECRET_FIELDS: &[(&str, &str)] = &[
    ("BundleInstallOptions", "connection"),
    ("BundleUninstallOptions", "connection"),
    ("BundleVersionCreateOptions", "connection"),
    ("InstalledPackage", "password"),
    ("Package2Version", "InstallKey"),
    ("Package2VersionCreateRequest", "InstallKey"),
    ("PackageAncestryOptions", "connection"),
    ("PackageInstallCreateRequest", "Password"),
    ("PackageOptions", "connection"),
    ("PackageUploadRequest", "Password"),
    ("PackageVersionCreateRequest", "InstallKey"),
    ("PackageVersionDependencyOptions", "connection"),
    ("PackageVersionOptions", "connection"),
    ("PackageVersionUpdateOptions", "InstallKey"),
    ("SubscriberPackageVersionOptions", "connection"),
    ("SubscriberPackageVersionOptions", "password"),
];

/// Whether the field `wire_name` of the struct `rust_name` is a secret.
pub(super) fn is_secret(rust_name: &str, wire_name: &str) -> bool {
    SECRET_FIELDS.contains(&(rust_name, wire_name))
}
