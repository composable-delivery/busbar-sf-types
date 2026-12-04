//! `busbar_sf_types::component`: only a metadata component or settings type implements
//! [`MetadataType`], and only one whose base chain reaches `MetadataWithContent` implements
//! [`WithContent`].

use busbar_sf_types::component::{MetadataType, WithContent};
use busbar_sf_types::CustomObject;
use busbar_sf_types::Flow;
use busbar_sf_types::{ApexCodeUnitStatus, ApexEmailNotification};
use busbar_sf_types::{PermissionSet, Profile};
use static_assertions::assert_not_impl_any;

mod api_name;
mod with_content;

// A nested value type (an element of `ApexEmailNotifications`) and an enum are not components.
assert_not_impl_any!(ApexEmailNotification: MetadataType, WithContent);
assert_not_impl_any!(ApexCodeUnitStatus: MetadataType, WithContent);

// Components whose base chain stops at `Metadata` have no content.
assert_not_impl_any!(CustomObject: WithContent);
assert_not_impl_any!(Flow: WithContent);
assert_not_impl_any!(PermissionSet: WithContent);
assert_not_impl_any!(Profile: WithContent);
