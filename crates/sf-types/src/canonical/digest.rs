//! [`Digest`], [`Digests`] and the [`Comparison`] of two documents' digests.

use super::VERSION;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

/// The prefix of the text of a [`Digest`]: the canonical form's version and the hash.
const PREFIX: &str = "sf-canonical-v1:blake3:";

/// A BLAKE3 digest of the canonical form of a document, or of a part of it.
///
/// Its text names the version of the canonical form and the hash, then gives the 32 bytes in
/// lowercase hexadecimal: `sf-canonical-v1:blake3:` and 64 digits. A digest of one version is
/// never equal to a digest of another, and its text says which version made it.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::canonical::Digest;
///
/// let text = format!("sf-canonical-v1:blake3:{}", "ab".repeat(32));
/// let digest: Digest = text.parse()?;
/// assert_eq!(digest.to_string(), text);
/// assert!("sf-canonical-v2:blake3:00".parse::<Digest>().is_err());
/// # Ok::<(), busbar_sf_types::canonical::ParseDigestError>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest([u8; 32]);

impl Digest {
    pub(super) const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Returns the 32 bytes of the digest.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(PREFIX)?;
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// The error of reading a [`Digest`] from text that is not `sf-canonical-v1:blake3:` and 64
/// lowercase hexadecimal digits.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("not a digest of canonical form version {VERSION}: {text:?}")]
pub struct ParseDigestError {
    text: String,
}

impl FromStr for Digest {
    type Err = ParseDigestError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || ParseDigestError { text: text.into() };
        let hex = text.strip_prefix(PREFIX).ok_or_else(error)?;
        if hex.len() != 64 {
            return Err(error());
        }
        let mut bytes = [0_u8; 32];
        let (pairs, _) = hex.as_bytes().as_chunks::<2>();
        for (byte, &[high, low]) in bytes.iter_mut().zip(pairs) {
            let digit = |c: u8| match c {
                b'0'..=b'9' => Some(c - b'0'),
                b'a'..=b'f' => Some(c - b'a' + 10),
                _ => None,
            };
            let (Some(high), Some(low)) = (digit(high), digit(low)) else {
                return Err(error());
            };
            *byte = high << 4 | low;
        }
        Ok(Self(bytes))
    }
}

impl Serialize for Digest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Digest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

/// The digests of one document read against its type.
///
/// [`basis`](Self::basis) is the digest of what the others were read from besides the
/// document. [`ordered`](Self::ordered) keeps the document order of every list whose order is not known
/// to be meaningless; [`order_free`](Self::order_free) leaves out the order of the
/// [unclassified](crate::descriptor::ListSemantics::Unclassified) lists. The two differ only
/// when the document has an unclassified list of more than one item, and
/// [`unclassified`](Self::unclassified) names each such list. [`compare`](Self::compare)
/// reads two documents' digests.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Digests {
    pub(super) basis: Digest,
    pub(super) ordered: Digest,
    pub(super) order_free: Digest,
    pub(super) unclassified: Vec<UnclassifiedList>,
}

impl Digests {
    /// Returns the digest of what these digests depend on besides the document: the version
    /// of the canonical form, the facts of the type's descriptors, and the options, as
    /// [`basis`](super::basis()) gives it.
    ///
    /// Digests made by two builds of this crate, or with two sets of options, are compared
    /// only when their bases are equal. A store of digests keeps the basis beside them, and
    /// makes again the digests whose basis is not the one it now reads with.
    #[must_use]
    pub const fn basis(&self) -> Digest {
        self.basis
    }

    /// Returns the digest of the canonical form with each unclassified list in document order.
    #[must_use]
    pub const fn ordered(&self) -> Digest {
        self.ordered
    }

    /// Returns the digest of the canonical form with the items of each unclassified list in an
    /// order of their own.
    #[must_use]
    pub const fn order_free(&self) -> Digest {
        self.order_free
    }

    /// Returns the unclassified lists of more than one item, one entry for each schema path,
    /// ordered by path.
    #[must_use]
    pub fn unclassified(&self) -> &[UnclassifiedList] {
        &self.unclassified
    }

    /// Compares two documents' digests.
    ///
    /// The result is [`Comparison::DifferentBasis`] when the [bases](Self::basis) differ,
    /// whatever the other digests are. Otherwise it is [`Comparison::Same`] when the ordered
    /// digests are equal, [`Comparison::Different`] when the order-free digests differ, and
    /// [`Comparison::SameUpToOrder`] otherwise: the documents hold the same items and differ
    /// only in the order of unclassified lists, which no source says is or is not meaningful.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Comparison {
        if self.basis != other.basis {
            return Comparison::DifferentBasis;
        }
        if self.ordered == other.ordered {
            return Comparison::Same;
        }
        if self.order_free != other.order_free {
            return Comparison::Different;
        }
        let paths: BTreeSet<&str> = self
            .unclassified
            .iter()
            .chain(&other.unclassified)
            .map(|list| list.path.as_str())
            .collect();
        let at = |digests: &Self, path: &str| {
            digests
                .unclassified
                .iter()
                .find(|list| list.path == path)
                .map(|list| list.ordered)
        };
        let lists = paths
            .into_iter()
            .filter(|path| at(self, path) != at(other, path))
            .map(str::to_owned)
            .collect();
        Comparison::SameUpToOrder { lists }
    }
}

/// The unclassified lists of more than one item at one schema path of a document.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnclassifiedList {
    pub(super) path: String,
    pub(super) lists: usize,
    pub(super) ordered: Digest,
    pub(super) order_free: Digest,
}

impl UnclassifiedList {
    /// Returns the schema path of the list: the type's name, then the wire name of each field,
    /// such as `Flow/decisions/rules/conditions`.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the number of lists of more than one item at the path.
    #[must_use]
    pub const fn lists(&self) -> usize {
        self.lists
    }

    /// Returns the digest of the order of the items of those lists.
    #[must_use]
    pub const fn ordered(&self) -> Digest {
        self.ordered
    }

    /// Returns the digest of the items of those lists, without their order.
    #[must_use]
    pub const fn order_free(&self) -> Digest {
        self.order_free
    }
}

/// What two documents' [`Digests`] say of the documents.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Comparison {
    /// The digests were made from different facts of the types, with different options, or
    /// as documents of different types, so they say nothing of whether the documents are the
    /// same. Make both again with one build of the crate and one set of options.
    DifferentBasis,
    /// The canonical forms are the same, order included.
    Same,
    /// The canonical forms differ in more than the order of unclassified lists.
    Different,
    /// The canonical forms differ only in the order of the items of unclassified lists. No
    /// source says whether that order is meaningful, so the documents may or may not be the
    /// same.
    SameUpToOrder {
        /// The schema paths of the lists whose order differs.
        lists: Vec<String>,
    },
}
