//! Text of a known kind: the types that stand in place of `String` in a field whose text the
//! reference page of its type states is the name of an object, the name of a field or a
//! formula.
//!
//! The page states what the text names. Where it does not also state the form of a field's
//! name, the form `Object.Field` of a [`FieldPath`] rests on the documents of the retrieves
//! this crate is tested against, every one of which has it.
//!
//! | Type | The text is | Example | Accepts |
//! |---|---|---|---|
//! | [`ObjectName`] | the API name of an object | `Invoice__c` | an API name ([`API_NAME_PATTERN`]) |
//! | [`FieldPath`] | an object, a `.`, and a field of it | `Account.Industry` | two API names joined by one `.` ([`FIELD_PATH_PATTERN`]) |
//! | [`Formula`] | one formula | `Amount > 1000` | every text |
//!
//! An [`ObjectName`] and a [`FieldPath`] are made by parsing, and a text that does not have
//! the form is refused, in a document as in code: a document whose element holds one is not
//! read. An optional field of either reads an empty element as absent. No type checks that an org has the object or the field, or that a formula compiles.
//! Each holds the text exactly as given and reads and writes as a string.
//!
//! The descriptor of a field of one of these types has the matching
//! [`TextKind`](crate::descriptor::TextKind) as its
//! [`text_kind`](crate::descriptor::FieldDescriptor::text_kind).
//!
//! # Examples
//!
//! ```
//! use busbar_sf_types::text::{FieldPath, ObjectName};
//!
//! let object: ObjectName = "Invoice__c".parse()?;
//! assert_eq!(object.as_str(), "Invoice__c");
//!
//! let path: FieldPath = "Account.Industry".parse()?;
//! assert_eq!(path.object(), "Account");
//! assert_eq!(path.field(), "Industry");
//!
//! assert!("Account Industry".parse::<FieldPath>().is_err());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

/// Implements, for a type that holds its text in a `String` named `text`, the reads,
/// conversions to text and comparisons every type of this module has.
macro_rules! text_type {
    ($name:ident) => {
        impl $name {
            /// Returns the text, as given.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.text
            }

            /// Returns the text, consuming the value.
            #[must_use]
            pub fn into_string(self) -> String {
                self.text
            }
        }

        impl std::fmt::Display for $name {
            /// Writes the text as given.
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.text)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.text
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.text
            }
        }

        impl PartialEq<str> for $name {
            fn eq(&self, other: &str) -> bool {
                self.text == other
            }
        }

        impl PartialEq<&str> for $name {
            fn eq(&self, other: &&str) -> bool {
                self.text == *other
            }
        }
    };
}
use text_type;

mod api_name;
mod field_path;
mod formula;
mod object_name;

pub use api_name::{ApiNameError, API_NAME_PATTERN};
pub use field_path::{FieldPath, ParseFieldPathError, FIELD_PATH_PATTERN};
pub use formula::Formula;
pub use object_name::{ObjectName, ParseObjectNameError};
