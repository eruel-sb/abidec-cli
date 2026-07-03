//! Hexadecimal helpers shared by the decoder and the CLI.

use std::fmt;

/// Reasons a hexadecimal string cannot be read as bytes.
#[derive(Debug, PartialEq, Eq)]
pub enum HexError {
    Empty,
    OddLength(usize),
    InvalidDigit { index: usize, byte: u8 },
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::Empty => write!(f, "hex input is empty"),
            HexError::OddLength(len) => write!(f, "hex input has odd length {len}"),
            HexError::InvalidDigit { index, byte } => {
                write!(f, "invalid hex digit {:?} at index {index}", *byte as char)
            }
        }
    }
}

/// Drop a leading `0x` or `0X` prefix when present.
pub fn strip_prefix(input: &str) -> &str {
    input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input)
}

/// Decode hexadecimal text into bytes.
pub fn decode(input: &str) -> Result<Vec<u8>, HexError> {
    let text = strip_prefix(input.trim());
    if text.is_empty() {
        return Err(HexError::Empty);
    }
    if text.len() % 2 != 0 {
        return Err(HexError::OddLength(text.len()));
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    for (index, pair) in text.as_bytes().chunks(2).enumerate() {
        let hi = digit(pair[0], index * 2)?;
        let lo = digit(pair[1], index * 2 + 1)?;
        out.push(hi << 4 | lo);
    }
    Ok(out)
}

fn digit(byte: u8, index: usize) -> Result<u8, HexError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(HexError::InvalidDigit { index, byte: other }),
    }
}

/// Encode bytes as lowercase hexadecimal without a prefix.
pub fn encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_with_prefix() {
        assert_eq!(decode("0x00ff").unwrap(), vec![0x00, 0xff]);
    }

    #[test]
    fn rejects_odd_length() {
        assert_eq!(decode("0xabc"), Err(HexError::OddLength(3)));
    }

    #[test]
    fn round_trips() {
        let bytes = vec![0xde, 0xad, 0xbe, 0xef];
        assert_eq!(decode(&encode(&bytes)).unwrap(), bytes);
    }
}
