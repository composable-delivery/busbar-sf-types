//! The API version of every component, as the decimal an `apiVersion` element holds.

use std::str::FromStr;

use busbar_sf_types::{Decimal, API_VERSION};

use crate::error::Error;

/// Returns [`API_VERSION`] as the decimal an `apiVersion` element holds.
///
/// # Errors
///
/// Returns [`Error::ApiVersion`] when the constant is not a decimal number.
pub fn api_version() -> Result<Decimal, Error> {
    Decimal::from_str(API_VERSION).map_err(|source| Error::ApiVersion {
        value: API_VERSION,
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constant_is_a_decimal() {
        let decimal = api_version().expect("the constant is a decimal");
        assert!(
            decimal.is_sign_positive() && !decimal.is_zero(),
            "{decimal}"
        );
    }
}
