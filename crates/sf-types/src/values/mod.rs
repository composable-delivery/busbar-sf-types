//! Checked Salesforce values: text and numbers whose platform rule is stricter than the
//! describe type of the fields that hold them.
//!
//! | Type | Rule | Feature | Fields that hold it (`sf-typegen`'s `VALUE_TYPE_FIELDS`) |
//! |---|---|---|---|
//! | [`DurationDays`] | 1 to 30 | always | `ScratchOrgInfo.DurationDays` |
//! | [`Features`] | `;`-separated names | always | `ScratchOrgInfo.Features` |
//! | `Username` | an email address form, at most 80 characters | `text-pattern` | `ScratchOrgInfo.{Username, SignupUsername}`, `User.Username` (in `New…` only) |
//! | `OrgName` | 1 to 80 ASCII characters | `text-pattern` | `ScratchOrgInfo.OrgName` (in `New…` only) |
//! | `Origin` | an HTTPS origin | `origin` | `ScratchOrgInfo.LoginUrl` (on the record) |
//!
//! A describe `url` field in general stays text: it holds whatever a user typed.
//!
//! Each text type checks its `*_PATTERN` constant through `TextPattern`, the one
//! implementation of the rule "a type's `FromStr` accepts exactly what its JSON Schema
//! pattern matches". `TextPattern` needs the `regex` crate, so it and the types that use it
//! sit behind `text-pattern`; with no feature on, this module compiles only [`DurationDays`]
//! and [`Features`].
//!
//! `busbar-sf-client` and `busbar-sf-rest` re-export these types at their earlier paths.

mod duration_days;
mod features;
#[cfg(feature = "text-pattern")]
mod org_name;
#[cfg(feature = "origin")]
mod origin;
#[cfg(feature = "text-pattern")]
mod text_pattern;
#[cfg(feature = "text-pattern")]
mod username;

pub use duration_days::{DurationDays, DurationDaysOutOfRange};
pub use features::Features;
#[cfg(feature = "text-pattern")]
pub use org_name::{OrgName, ParseOrgNameError, ORG_NAME_PATTERN};
#[cfg(feature = "origin")]
pub use origin::{JoinOriginError, Origin, ParseOriginError, ORIGIN_PATTERN};
#[cfg(feature = "text-pattern")]
pub use text_pattern::{TextPattern, CONTROL_OR_FORMAT_CHARACTER_PATTERN};
#[cfg(feature = "text-pattern")]
pub use username::{ParseUsernameError, Username, USERNAME_PATTERN};
