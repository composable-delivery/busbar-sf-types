//! The check that the strict readers of the data files make of each list of names.

use serde_json::Value;
use std::cmp::Ordering;
use std::fmt;

/// Why a list of names in a data file was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NameListError {
    /// A name in the list is empty.
    #[error("`{list}` has an empty name")]
    Empty {
        /// The list, as a path in the file such as `types.Alpha.features`.
        list: String,
    },
    /// A name is in the list more than once.
    #[error("`{list}` names `{name}` more than once")]
    Duplicate {
        /// The list.
        list: String,
        /// The name.
        name: String,
    },
    /// A name is in the list before one that sorts first.
    #[error("`{list}` is not in ascending order at `{name}`")]
    Unsorted {
        /// The list.
        list: String,
        /// The first name that is out of order.
        name: String,
    },
}

/// Checks that `items`, the names of the list `list`, are not empty and are in strictly
/// ascending order.
pub(super) fn check_ascending<T: Ord + fmt::Display>(
    list: &str,
    items: impl IntoIterator<Item = T>,
) -> Result<(), NameListError> {
    let mut previous: Option<T> = None;
    for item in items {
        let name = item.to_string();
        if name.is_empty() {
            return Err(NameListError::Empty {
                list: list.to_owned(),
            });
        }
        if let Some(before) = &previous {
            match before.cmp(&item) {
                Ordering::Less => {}
                Ordering::Equal => {
                    return Err(NameListError::Duplicate {
                        list: list.to_owned(),
                        name,
                    })
                }
                Ordering::Greater => {
                    return Err(NameListError::Unsorted {
                        list: list.to_owned(),
                        name,
                    })
                }
            }
        }
        previous = Some(item);
    }
    Ok(())
}

/// The strings of the array `value`, in order; nothing when `value` is absent or not an array,
/// and a member that is not a string is skipped, which the typed read that follows refuses.
pub(super) fn strings(value: Option<&Value>) -> impl Iterator<Item = &str> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_must_be_strictly_ascending_and_without_empty_names() {
        assert_eq!(check_ascending("l", ["a", "b", "c"]), Ok(()));
        assert_eq!(
            check_ascending("l", ["a", ""]),
            Err(NameListError::Empty { list: "l".into() })
        );
        assert_eq!(
            check_ascending("l", ["a", "b", "b"]),
            Err(NameListError::Duplicate {
                list: "l".into(),
                name: "b".into()
            })
        );
        assert_eq!(
            check_ascending("l", ["b", "a"]),
            Err(NameListError::Unsorted {
                list: "l".into(),
                name: "a".into()
            })
        );
    }
}
