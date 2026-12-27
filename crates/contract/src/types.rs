//! Where the types of a space stand.

use crate::Key;

/// The word in the front matter that names the type of a page.
pub const TYPE_WORD: &str = "type";

/// The folder at the top of a space that holds them.
const TYPES: &str = "types/";

/// The address of the type with this name, such as `types/product`. `None` if no type can have the name.
#[must_use]
pub fn type_at(name: &str) -> Option<Key> {
    let key = Key::parse(&format!("{TYPES}{name}")).ok()?;
    is_type(&key).then_some(key)
}

/// The name of the type at this address, or `None` if no type stands there. What lies deeper is none.
#[must_use]
pub fn type_name(key: &Key) -> Option<&str> {
    key.as_str().strip_prefix(TYPES).filter(|name| !name.contains('/') && !crate::is_beside(key))
}

/// Whether a type stands at this address.
#[must_use]
pub fn is_type(key: &Key) -> bool {
    type_name(key).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_stands_one_step_deep_at_the_top() {
        assert_eq!(type_at("product").unwrap().as_str(), "types/product");
        for name in ["", "Product", "a product", "product/old", "collection.views", "collection.rules"] {
            assert_eq!(type_at(name), None, "{name}");
        }
        for page in [
            "types",
            "types/product/collection.views",
            "types/product/old",
            "shop/types/product",
            "typesetting/a",
        ] {
            assert!(!is_type(&Key::parse(page).unwrap()), "{page}");
        }
        assert_eq!(type_name(&Key::parse("types/product").unwrap()), Some("product"));
    }
}
