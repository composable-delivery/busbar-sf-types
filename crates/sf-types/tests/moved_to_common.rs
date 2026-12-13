//! `CurrencyIsoCode`, `PeriodTypes` and `ApplicationSourceType` are held by components of
//! several categories, so they live in `common`; their paths at the crate root are the paths
//! they had when each lived in the module of its one category.

use busbar_sf_types::{common, ApplicationSourceType, CurrencyIsoCode, PeriodTypes};

#[test]
fn the_crate_root_names_the_types_that_live_in_common() {
    let currency: common::CurrencyIsoCode = CurrencyIsoCode::default();
    let period: common::PeriodTypes = PeriodTypes::default();
    let source: common::ApplicationSourceType = ApplicationSourceType::default();
    assert_eq!(currency, common::CurrencyIsoCode::default());
    assert_eq!(period, common::PeriodTypes::default());
    assert_eq!(source, common::ApplicationSourceType::default());
}
