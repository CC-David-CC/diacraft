//! A JSON object from a list of pairs, built in one place.

use serde_json::{Map, Value};

/// The object of `pairs`, the map `pairs.into_iter().collect()` makes: of two equal keys the last wins.
///
/// `Map`'s `FromIterator` is `BTreeMap`'s, which sorts the pairs, and the standard library writes that sort out again for every kind of iterator it is given. Collect an object
/// from an iterator through here, so that they share one.
pub fn json_object(pairs: impl IntoIterator<Item = (String, Value)>) -> Map<String, Value> {
    json_object_of_list(pairs.into_iter().collect())
}

#[inline(never)]
fn json_object_of_list(pairs: Vec<(String, Value)>) -> Map<String, Value> {
    pairs.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::json_object;

    #[test]
    fn json_object_makes_the_object_that_collect_makes() {
        // Keys that repeat and that differ only by case, in no order: the last of two equal keys wins.
        let pairs = || [("b", 1), ("a", 2), ("B", 3), ("a", 4), ("b", 5)].into_iter().map(|(k, v)| (k.to_owned(), json!(v)));
        let ours = json_object(pairs());
        assert_eq!(ours, pairs().collect::<Map<String, Value>>());
        assert_eq!(ours.len(), 3);
        assert_eq!(ours.get("a"), Some(&json!(4)));
        assert_eq!(ours.get("b"), Some(&json!(5)));
        assert!(json_object(std::iter::empty()).is_empty());
        // The order the object is written in is the order `collect` gives it.
        assert_eq!(Value::Object(ours).to_string(), Value::Object(pairs().collect()).to_string());
    }
}
