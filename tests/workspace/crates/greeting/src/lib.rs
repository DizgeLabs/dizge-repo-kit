//! A library with two features, one of which needs the other.

/// Greets someone by name.
///
/// ```
/// assert_eq!(greeting::greet("Ada"), "Hello, Ada!");
/// ```
#[must_use]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(feature = "loud")]
#[must_use]
pub fn shout(name: &str) -> String {
    greet(name).to_uppercase()
}

#[cfg(feature = "twice")]
#[must_use]
pub fn shout_twice(name: &str) -> String {
    shout(name).repeat(2)
}
