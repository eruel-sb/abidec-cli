# abidec-cli

Decode static ABI return data into typed values. Every static type occupies one
32 byte word, so the decoder reads words left to right and formats each as a
decimal integer, a `0x` address, a boolean, or a hex blob.

## Quick start

```sh
cargo build --release
abidec uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a00000000000000000000000000112233445566778899aabbccddeeff0011223344
```

```
uint256 42
address 0x00112233445566778899aabbccddeeff0011223344
```

## Arguments

| Name | Kind | Description |
| --- | --- | --- |
| `types` | positional | Comma separated list of `uint256`, `int256`, `address`, `bool`, `bytes32`. |
| `data` | positional | Hex encoded return data; the `0x` prefix is optional. |
| `-o, --offset` | option | Skip this many leading words before decoding. |
| `-j, --json` | flag | Render the decoded values as a JSON array. |
| `-h, --help` | flag | Print usage and exit 0. |
| `-V, --version` | flag | Print the version line and exit 0. |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Values decoded and printed. |
| 1 | Data could not be decoded: bad padding, dirty bool, or short input. |
| 2 | Command line rejected: unknown type, odd length hex, or bad offset. |

## Examples

Signed integers keep their sign, and booleans print as `true` / `false`:

```sh
abidec int256,bool 0xfffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff60000000000000000000000000000000000000000000000000000000000000001
```

```
int256 -10
bool true
```

JSON output is a flat array, one string per value:

```sh
abidec --json bytes32 0xdeadbeef00000000000000000000000000000000000000000000000000000000
```

```
["0xdeadbeef00000000000000000000000000000000000000000000000000000000"]
```

## Tests

```sh
cargo test
```

The suite covers word splitting, negative `int256` values, address padding,
dirty booleans, and the JSON renderer.
