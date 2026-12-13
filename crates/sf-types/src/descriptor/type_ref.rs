//! [`TypeRef`], the link from one descriptor to another.

use super::TypeDescriptor;
use serde::{Serialize, Serializer};
use std::fmt;
use std::hash::{Hash, Hasher};

/// A reference from a descriptor to another generated type's [`TypeDescriptor`], compared by
/// identity.
///
/// Types refer to one another in cycles (a flow element holds connectors that name flow
/// elements), so a reference cannot be compared, hashed, printed or serialized by following
/// it. A `TypeRef` is equal to another when both name the same type, that is the same
/// [`module`](TypeDescriptor::module) and [`rust_name`](TypeDescriptor::rust_name). It prints
/// and serializes as the type's path inside the crate, such as `metadata::apex::ApexTrigger`.
///
/// The referenced type's Cargo feature is always enabled when the referring type's is: the
/// generated `[features]` table makes each feature enable the features of every module its
/// types name. A `TypeRef` therefore never dangles.
#[derive(Clone, Copy)]
pub struct TypeRef(&'static TypeDescriptor);

impl TypeRef {
    /// Creates a reference to `descriptor`.
    #[must_use]
    pub const fn new(descriptor: &'static TypeDescriptor) -> Self {
        Self(descriptor)
    }

    /// Returns the referenced descriptor.
    #[must_use]
    pub const fn get(self) -> &'static TypeDescriptor {
        self.0
    }
}

impl PartialEq for TypeRef {
    fn eq(&self, other: &Self) -> bool {
        self.0.module() == other.0.module() && self.0.rust_name() == other.0.rust_name()
    }
}

impl Eq for TypeRef {}

impl Hash for TypeRef {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.module().hash(state);
        self.0.rust_name().hash(state);
    }
}

impl fmt::Display for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}::{}", self.0.module(), self.0.rust_name())
    }
}

impl fmt::Debug for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TypeRef({self})")
    }
}

impl Serialize for TypeRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for TypeRef {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "TypeRef".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "The path of a generated type inside the crate, such as `metadata::apex::ApexTrigger`."
        })
    }
}
