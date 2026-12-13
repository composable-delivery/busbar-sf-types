//! The files of the checkout of [sf-metadata-fixtures] under `tests/fixtures`: the Metadata API
//! retrieves of one scratch org at each API version.
//!
//! The checkout is a git submodule, so the commit it is at is the commit this repository names.
//!
//! [sf-metadata-fixtures]: https://github.com/composable-delivery/sf-metadata-fixtures
use std::path::PathBuf;

/// Returns the path of the file or directory `relative` of the checkout, such as
/// `retrieved/68.0/settings/Account.settings`.
///
/// # Panics
///
/// Panics, naming the command that fetches the checkout, when `relative` is not in it.
pub fn fixture_path(relative: &str) -> PathBuf {
    let path = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures")).join(relative);
    assert!(
        path.exists(),
        "{} is absent; fetch the checkout of sf-metadata-fixtures with \
         `git submodule update --init`",
        path.display()
    );
    path
}
