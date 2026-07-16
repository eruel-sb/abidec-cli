//! Command line parsing and output rendering for `abidec`.

use std::fmt;

use crate::decode::{self, AbiType};
use crate::hex;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const USAGE: &str = "\
abidec - decode static ABI return data

usage:
  abidec [options] <types> <data>

types  comma separated list of uint256, int256, address, bool, bytes32
data   hex encoded return data, with or without the 0x prefix

options:
  -o, --offset <words>  skip leading words (default 0)
  -j, --json            render the values as a JSON array
  -h, --help            print this message
  -V, --version         print the version line
";

#[derive(Debug)]
pub struct Options {
    pub types: Vec<AbiType>,
    pub data: Vec<u8>,
    pub offset: usize,
    pub json: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    Usage(String),
    Decode(decode::DecodeError),
}

impl CliError {
    pub fn code(&self) -> u8 {
        match self {
            CliError::Usage(_) => 2,
            CliError::Decode(_) => 1,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(message) => write!(f, "{message}"),
            CliError::Decode(err) => write!(f, "{err}"),
        }
    }
}

impl From<decode::DecodeError> for CliError {
    fn from(err: decode::DecodeError) -> Self {
        CliError::Decode(err)
    }
}

#[derive(Debug)]
pub enum Parsed {
    Help,
    Version,
    Run(Options),
}

pub fn parse<I>(args: I) -> Result<Parsed, CliError>
where
    I: IntoIterator<Item = String>,
{
    let mut positional: Vec<String> = Vec::new();
    let mut offset = 0usize;
    let mut json = false;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Parsed::Help),
            "-V" | "--version" => return Ok(Parsed::Version),
            "-j" | "--json" => json = true,
            "-o" | "--offset" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| CliError::Usage("--offset needs a value".to_string()))?;
                offset = raw
                    .parse()
                    .map_err(|_| CliError::Usage(format!("bad offset {raw:?}")))?;
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(CliError::Usage(format!("unknown option {other:?}")));
            }
            other => positional.push(other.to_string()),
        }
    }
    if positional.len() != 2 {
        return Err(CliError::Usage("expected <types> and <data>".to_string()));
    }
    let types = parse_types(&positional[0])?;
    let data = hex::decode(&positional[1]).map_err(|err| CliError::Usage(err.to_string()))?;
    Ok(Parsed::Run(Options { types, data, offset, json }))
}

fn parse_types(raw: &str) -> Result<Vec<AbiType>, CliError> {
    if raw.trim().is_empty() {
        return Err(CliError::Usage("type list is empty".to_string()));
    }
    raw.split(',')
        .map(|item| {
            let name = item.trim();
            AbiType::parse(name)
                .ok_or_else(|| CliError::Usage(format!("unsupported type {name:?}")))
        })
        .collect()
}

pub fn render(options: &Options, values: &[String]) -> String {
    if options.json {
        let quoted: Vec<String> = values.iter().map(|value| format!("\"{value}\"")).collect();
        format!("[{}]\n", quoted.join(","))
    } else {
        let mut out = String::new();
        for (ty, value) in options.types.iter().zip(values) {
            out.push_str(&format!("{} {}\n", ty.name(), value));
        }
        out
    }
}

pub fn run<I>(args: I) -> Result<String, CliError>
where
    I: IntoIterator<Item = String>,
{
    match parse(args)? {
        Parsed::Help => Ok(USAGE.to_string()),
        Parsed::Version => Ok(format!("abidec {VERSION}\n")),
        Parsed::Run(options) => {
            let tail = decode::skip_words(&options.data, options.offset)?;
            let values = decode::decode(&options.types, tail)?;
            Ok(render(&options, &values))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_types_and_data() {
        match parse(args(&["uint256,bool", "0x2a"])).unwrap() {
            Parsed::Run(options) => {
                assert_eq!(options.types, vec![AbiType::Uint256, AbiType::Bool]);
                assert_eq!(options.data, vec![0x2a]);
                assert_eq!(options.offset, 0);
                assert!(!options.json);
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn rejects_unknown_type() {
        let err = parse(args(&["uint128", "0x00"])).unwrap_err();
        assert_eq!(err.code(), 2);
    }

    #[test]
    fn renders_json_array() {
        let options = Options {
            types: vec![AbiType::Uint256],
            data: vec![0u8; decode::WORD],
            offset: 0,
            json: true,
        };
        assert_eq!(render(&options, &["7".to_string()]), "[\"7\"]\n");
    }
}
