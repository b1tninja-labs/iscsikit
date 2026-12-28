//! The `key=value` text format (RFC 7143 section 6.1).

/// The longest key name (a standard-label).
const MAX_KEY: usize = 63;

/// The text is not a sequence of null-terminated `key=value` pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextError;

/// Split a complete logical text data segment into pairs.
pub fn parse(data: &[u8]) -> Result<Vec<(&str, &str)>, TextError> {
    if data.is_empty() {
        return Ok(Vec::new());
    }
    let body = data.strip_suffix(&[0]).ok_or(TextError)?;
    body.split(|&byte| byte == 0)
        .map(|pair| {
            let pair = std::str::from_utf8(pair).map_err(|_| TextError)?;
            let (key, value) = pair.split_once('=').ok_or(TextError)?;
            // '#' is not part of a standard-label but appears in X#NodeArchitecture.
            let valid = key.len() <= MAX_KEY
                && key.starts_with(|c: char| c.is_ascii_alphabetic())
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-+@_#".contains(&b));
            if valid {
                Ok((key, value))
            } else {
                Err(TextError)
            }
        })
        .collect()
}

/// Append one pair and its null delimiter.
pub fn push(out: &mut Vec<u8>, key: &str, value: &str) {
    out.extend_from_slice(key.as_bytes());
    out.push(b'=');
    out.extend_from_slice(value.as_bytes());
    out.push(0);
}

/// A numerical-value: an unsigned decimal or hexadecimal constant.
pub fn number(value: &str) -> Option<u64> {
    let (digits, radix) = match value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        Some(hex) => (hex, 16),
        None => (value, 10),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    u64::from_str_radix(digits, radix).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs() {
        assert_eq!(
            parse(b"A=1\0B=x=y\0C=\0").unwrap(),
            [("A", "1"), ("B", "x=y"), ("C", "")]
        );
        assert_eq!(parse(b"").unwrap(), []);
        for bad in [
            &b"A=1"[..],
            b"A\0",
            b"=1\0",
            b"1=1\0",
            b"A=\xff\0",
            b"\0",
            b"A=1\0\0",
        ] {
            assert_eq!(parse(bad), Err(TextError), "{bad:?}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(number("8192"), Some(8192));
        assert_eq!(number("0x2000"), Some(8192));
        for bad in ["", "-1", "+1", "0x", "1 ", "99999999999999999999"] {
            assert_eq!(number(bad), None, "{bad}");
        }
    }
}
