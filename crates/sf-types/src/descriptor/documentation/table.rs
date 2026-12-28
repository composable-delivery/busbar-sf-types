//! The macro that defines the statics of the generated `documentation_table` module.

/// Defines the statics of the generated `documentation_table` module: `GUIDE`, the title of
/// the guide, and `PAGES`, the URL of each page by the name of its type, sorted by name as the
/// lookup by binary search needs.
///
/// A page is the name of its type and the end of its URL; the URL is `base` followed by that
/// end.
macro_rules! documentation_statics {
    (
        guide $guide:literal
        base $base:literal
        pages { $($name:literal $page:literal,)* }
    ) => {
        pub(crate) static GUIDE: &str = $guide;
        pub(crate) static PAGES: &[(&str, &str)] = &[$(($name, concat!($base, $page))),*];
    };
}
pub(crate) use documentation_statics;
