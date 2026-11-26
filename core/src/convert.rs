//! Wakuchin conversion functions

use crate::symbol;

fn char_to_wakuchin(char: char) -> Option<char> {
  match char {
    symbol::WAKUCHIN_W => Some(symbol::WAKUCHIN_EXTERNAL_W),
    symbol::WAKUCHIN_K => Some(symbol::WAKUCHIN_EXTERNAL_K),
    symbol::WAKUCHIN_C => Some(symbol::WAKUCHIN_EXTERNAL_C),
    symbol::WAKUCHIN_N => Some(symbol::WAKUCHIN_EXTERNAL_N),
    _ => None,
  }
}

fn wakuchin_to_char(char: char) -> Option<char> {
  match char {
    symbol::WAKUCHIN_EXTERNAL_W => Some(symbol::WAKUCHIN_W),
    symbol::WAKUCHIN_EXTERNAL_K => Some(symbol::WAKUCHIN_K),
    symbol::WAKUCHIN_EXTERNAL_C => Some(symbol::WAKUCHIN_C),
    symbol::WAKUCHIN_EXTERNAL_N => Some(symbol::WAKUCHIN_N),
    _ => None,
  }
}

/// Convert from internally used wakuchin chars to actual wakuchin chars.
/// This is useful when you want to display the wakuchin chars to the user.
///
/// # Arguments
///
/// * `chars` - internal wakuchin chars to convert
///
/// # Returns
///
/// * `Some(String)` - actual wakuchin chars
/// * `None` - if `chars` holds anything but the internal wakuchin chars
///   (see [`validate`](crate::validate))
///
/// # Examples
///
/// ```rust
/// use wakuchin::convert::chars_to_wakuchin;
///
/// assert_eq!(chars_to_wakuchin("WKCN").as_deref(), Some("わくちん"));
/// assert_eq!(chars_to_wakuchin("WKNCWKNC").as_deref(), Some("わくんちわくんち"));
/// assert_eq!(chars_to_wakuchin("WKCNX"), None);
/// ```
#[inline]
#[must_use]
pub fn chars_to_wakuchin(chars: &str) -> Option<String> {
  chars.chars().map(self::char_to_wakuchin).collect()
}

/// Convert from actual wakuchin chars to internally used wakuchin chars.
/// This is the inverse of `chars_to_wakuchin`.
///
/// # Arguments
///
/// * `chars` - actual wakuchin chars to convert
///
/// # Returns
///
/// * `Some(String)` - internal wakuchin chars
/// * `None` - if `chars` holds anything but the actual wakuchin chars
///   (see [`validate_external`](crate::validate_external))
///
/// # Examples
///
/// ```rust
/// use wakuchin::convert::wakuchin_to_chars;
///
/// assert_eq!(wakuchin_to_chars("わくちん").as_deref(), Some("WKCN"));
/// assert_eq!(wakuchin_to_chars("わくんちわくんち").as_deref(), Some("WKNCWKNC"));
/// assert_eq!(wakuchin_to_chars("WKCN"), None);
/// ```
#[inline]
#[must_use]
pub fn wakuchin_to_chars(chars: &str) -> Option<String> {
  chars.chars().map(self::wakuchin_to_char).collect()
}

#[cfg(test)]
mod test {
  use crate::{convert, symbol};

  #[test]
  fn test_char_to_wakuchin() {
    assert_eq!(
      convert::char_to_wakuchin(symbol::WAKUCHIN_W),
      Some(symbol::WAKUCHIN_EXTERNAL_W)
    );
    assert_eq!(
      convert::char_to_wakuchin(symbol::WAKUCHIN_K),
      Some(symbol::WAKUCHIN_EXTERNAL_K)
    );
    assert_eq!(
      convert::char_to_wakuchin(symbol::WAKUCHIN_C),
      Some(symbol::WAKUCHIN_EXTERNAL_C)
    );
    assert_eq!(
      convert::char_to_wakuchin(symbol::WAKUCHIN_N),
      Some(symbol::WAKUCHIN_EXTERNAL_N)
    );
    assert_eq!(convert::char_to_wakuchin('a'), None);
  }

  #[test]
  fn test_wakuchin_to_char() {
    assert_eq!(
      convert::wakuchin_to_char(symbol::WAKUCHIN_EXTERNAL_W),
      Some(symbol::WAKUCHIN_W)
    );
    assert_eq!(
      convert::wakuchin_to_char(symbol::WAKUCHIN_EXTERNAL_K),
      Some(symbol::WAKUCHIN_K)
    );
    assert_eq!(
      convert::wakuchin_to_char(symbol::WAKUCHIN_EXTERNAL_C),
      Some(symbol::WAKUCHIN_C)
    );
    assert_eq!(
      convert::wakuchin_to_char(symbol::WAKUCHIN_EXTERNAL_N),
      Some(symbol::WAKUCHIN_N)
    );
    assert_eq!(convert::wakuchin_to_char('a'), None);
  }

  #[test]
  fn test_chars_to_wakuchin() {
    assert_eq!(
      convert::chars_to_wakuchin("WKNCWKNC").as_deref(),
      Some("わくんちわくんち")
    );
    assert_eq!(convert::chars_to_wakuchin("WKCNX"), None);
  }

  #[test]
  fn test_wakuchin_to_chars() {
    assert_eq!(
      convert::wakuchin_to_chars("わくんちわくんち").as_deref(),
      Some("WKNCWKNC")
    );
    assert_eq!(convert::wakuchin_to_chars("わくうちん"), None);
  }
}
