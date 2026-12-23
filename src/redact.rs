use std::fmt;

/// Prints as `[redacted]` in place of a secret field in a `Debug` impl.
pub(crate) struct Redacted;

impl fmt::Debug for Redacted {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("[redacted]")
  }
}
