//! Decoding of static ABI return data into typed values.

use std::fmt;

use crate::hex;

/// Every static ABI value occupies exactly one 32 byte word.
pub const WORD: usize = 32;

/// Static ABI types understood by the decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Int256,
    Address,
    Bool,
    Bytes32,
}

impl AbiType {
    /// Parse a type name as it appears in a Solidity signature.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "uint256" | "uint" => Some(AbiType::Uint256),
            "int256" | "int" => Some(AbiType::Int256),
            "address" => Some(AbiType::Address),
            "bool" => Some(AbiType::Bool),
            "bytes32" => Some(AbiType::Bytes32),
            _ => None,
        }
    }

    /// Canonical spelling used in output and error messages.
    pub fn name(self) -> &'static str {
        match self {
            AbiType::Uint256 => "uint256",
            AbiType::Int256 => "int256",
            AbiType::Address => "address",
            AbiType::Bool => "bool",
            AbiType::Bytes32 => "bytes32",
        }
    }
}

/// Failures raised while decoding return data.
#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    LengthNotMultiple(usize),
    TooShort { need: usize, got: usize },
    BadBool([u8; WORD]),
    BadAddressPadding([u8; WORD]),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::LengthNotMultiple(len) => {
                write!(f, "data length {len} is not a multiple of {WORD}")
            }
            DecodeError::TooShort { need, got } => {
                write!(f, "need {need} bytes of data, got {got}")
            }
            DecodeError::BadBool(word) => {
                write!(f, "word 0x{} is not a valid bool", hex::encode(word))
            }
            DecodeError::BadAddressPadding(word) => {
                write!(f, "word 0x{} has dirty address padding", hex::encode(word))
            }
        }
    }
}

/// Decode `types` from the front of `data`, returning display strings.
pub fn decode(types: &[AbiType], data: &[u8]) -> Result<Vec<String>, DecodeError> {
    if data.len() % WORD != 0 {
        return Err(DecodeError::LengthNotMultiple(data.len()));
    }
    let need = types.len() * WORD;
    if data.len() < need {
        return Err(DecodeError::TooShort { need, got: data.len() });
    }
    types
        .iter()
        .enumerate()
        .map(|(index, ty)| format_word(*ty, word_at(data, index)))
        .collect()
}

/// Skip `offset` leading words, keeping the remaining tail.
pub fn skip_words(data: &[u8], offset: usize) -> Result<&[u8], DecodeError> {
    if data.len() % WORD != 0 {
        return Err(DecodeError::LengthNotMultiple(data.len()));
    }
    let skip = offset * WORD;
    if data.len() < skip {
        return Err(DecodeError::TooShort { need: skip, got: data.len() });
    }
    Ok(&data[skip..])
}

fn word_at(data: &[u8], index: usize) -> &[u8; WORD] {
    data[index * WORD..(index + 1) * WORD]
        .try_into()
        .expect("slice is one word wide")
}

fn format_word(ty: AbiType, word: &[u8; WORD]) -> Result<String, DecodeError> {
    match ty {
        AbiType::Uint256 => Ok(to_decimal(word)),
        AbiType::Int256 => Ok(to_signed_decimal(word)),
        AbiType::Address => format_address(word),
        AbiType::Bool => format_bool(word),
        AbiType::Bytes32 => Ok(format!("0x{}", hex::encode(word))),
    }
}

fn format_address(word: &[u8; WORD]) -> Result<String, DecodeError> {
    if word[..12].iter().any(|byte| *byte != 0) {
        return Err(DecodeError::BadAddressPadding(*word));
    }
    Ok(format!("0x{}", hex::encode(&word[12..])))
}

fn format_bool(word: &[u8; WORD]) -> Result<String, DecodeError> {
    if word[..31].iter().any(|byte| *byte != 0) || word[31] > 1 {
        return Err(DecodeError::BadBool(*word));
    }
    Ok(if word[31] == 1 { "true".to_string() } else { "false".to_string() })
}

fn to_decimal(bytes: &[u8]) -> String {
    let mut buf = bytes.to_vec();
    let mut digits: Vec<u8> = Vec::new();
    loop {
        let mut rem: u32 = 0;
        for byte in buf.iter_mut() {
            let cur = rem * 256 + u32::from(*byte);
            *byte = (cur / 10) as u8;
            rem = cur % 10;
        }
        digits.push(rem as u8);
        if buf.iter().all(|byte| *byte == 0) {
            break;
        }
    }
    while digits.len() > 1 && digits[digits.len() - 1] == 0 {
        digits.pop();
    }
    digits.iter().rev().map(|d| char::from(b'0' + *d)).collect()
}

fn to_signed_decimal(word: &[u8; WORD]) -> String {
    if word[0] & 0x80 == 0 {
        return to_decimal(word);
    }
    let mut magnitude = *word;
    for byte in magnitude.iter_mut() {
        *byte = !*byte;
    }
    for byte in magnitude.iter_mut().rev() {
        let (value, carry) = byte.overflowing_add(1);
        *byte = value;
        if !carry {
            break;
        }
    }
    format!("-{}", to_decimal(&magnitude))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_short_aliases() {
        assert_eq!(AbiType::parse("uint"), Some(AbiType::Uint256));
        assert_eq!(AbiType::parse("int"), Some(AbiType::Int256));
        assert_eq!(AbiType::parse("uint8"), None);
    }

    #[test]
    fn decodes_uint_and_address() {
        let mut data = [0u8; WORD * 2];
        data[WORD - 1] = 42;
        data[WORD * 2 - 20..].copy_from_slice(&[0xab; 20]);
        let values = decode(&[AbiType::Uint256, AbiType::Address], &data).unwrap();
        assert_eq!(values[0], "42");
        assert_eq!(values[1], format!("0x{}", "ab".repeat(20)));
    }

    #[test]
    fn decodes_negative_int() {
        let mut data = [0xffu8; WORD];
        data[WORD - 1] = 0xf6;
        assert_eq!(decode(&[AbiType::Int256], &data).unwrap(), vec!["-10"]);
    }

    #[test]
    fn rejects_dirty_bool() {
        let mut data = [0u8; WORD];
        data[WORD - 1] = 2;
        assert!(matches!(decode(&[AbiType::Bool], &data), Err(DecodeError::BadBool(_))));
    }

    #[test]
    fn rejects_short_data() {
        let data = [0u8; WORD];
        let err = decode(&[AbiType::Uint256, AbiType::Uint256], &data).unwrap_err();
        assert_eq!(err, DecodeError::TooShort { need: 64, got: 32 });
    }
}
