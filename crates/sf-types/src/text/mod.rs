//! Text of a known kind: the types that stand in place of `String` in a field whose text the
//! reference page of its type states is the name of an object, the path of a field or a
//! formula.
//!
//! | Type | The text is | Example |
//! |---|---|---|
//! | [`ObjectName`] | the API name of an object | `Invoice__c` |
//! | [`FieldPath`] | an object, a `.`, and a field of it | `Account.Industry` |
//! | [`Formula`] | one formula | `Amount > 1000` |
//!
//! Each type holds the text exactly as a document writes it, reads and writes as a string, and
//! refuses no text: a retrieved document is read whatever it holds. The type says what the
//! platform takes the text to be. It does not check that the object or field exists, or that a
//! formula compiles.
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
//! let object = ObjectName::from("Invoice__c");
//! assert_eq!(object.as_str(), "Invoice__c");
//!
//! let path = FieldPath::from("Account.Industry");
//! assert_eq!(path.object(), Some("Account"));
//! assert_eq!(path.field(), Some("Industry"));
//! ```

/// Implements, for a type that is one `String` named `text`, the conversions and comparisons
/// every type of this module has.
macro_rules! text_type {
    ($name:ident) => {
        impl $name {
            /// Returns the value that holds `text`, unchanged.
            #[must_use]
            pub fn new(text: impl Into<String>) -> Self {
                Self { text: text.into() }
            }

            /// Returns the text, as the document wrote it.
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
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.text)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.text
            }
        }

        impl From<String> for $name {
            fn from(text: String) -> Self {
                Self { text }
            }
        }

        impl From<&str> for $name {
            fn from(text: &str) -> Self {
                Self {
                    text: text.to_owned(),
                }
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

mod field_path;
mod formula;
mod object_name;

pub use field_path::FieldPath;
pub use formula::Formula;
pub use object_name::ObjectName;
