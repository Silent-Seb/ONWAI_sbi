//! Keeps secrets out of `{:?}` output. Generated structs with key material or bearer tokens print
//! those fields as [`Redacted`] (`<redacted>`), so logging a message does not leak them.

/// Stands in for a secret value in `Debug` output.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Redacted;

impl std::fmt::Debug for Redacted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_a_marker_and_keeps_option_shape() {
        assert_eq!(format!("{:?}", Redacted), "<redacted>");
        let some = Some("s3cret").map(|_| Redacted);
        assert_eq!(format!("{some:?}"), "Some(<redacted>)");
        assert_eq!(format!("{:?}", None::<&str>.map(|_| Redacted)), "None");
    }
}
