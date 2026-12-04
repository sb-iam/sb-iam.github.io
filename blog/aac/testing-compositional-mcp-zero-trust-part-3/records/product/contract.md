# jcheck frozen product contract v1

Status: SPECIFIED before product implementation. This file, the seed and corpus are P0
inputs, not observations. JSON profile and CLI are project choices. All product code
is Rust standard library only. Final mandatory cases are private evaluator inputs;
worker prompts may contain this contract and issue specifications, but must never
include or mount `corpus.json` or its decoded case files.

## Invocation and exits

Final syntax is `jcheck [--quiet] [--] FILE`. `--quiet` may appear once, before FILE.
An optional `--` ends option processing. Exactly one file is required. Unknown options,
repeated flags, flags after FILE, extra positional arguments, and a missing FILE exit 2,
write nothing to stdout and write exactly `usage: jcheck [--quiet] FILE\n` to stderr.
There is no stdin mode, help flag or short quiet alias. Before `--`, a FILE beginning
with `-` is an unknown option; after `--` it is a literal path. `-- --quiet` names a file.
Paths are interpreted by the OS; a directory, missing path or failed read exits 2 with
empty stdout and exactly `error: cannot read input\n` on stderr. Quiet mode does not
suppress invocation or read errors. No output includes the input path.

Valid input exits 0, writes exactly `valid\n` to stdout and nothing to stderr.
Invalid input exits 1, writes nothing to stdout and exactly
`invalid JSON at line L column C\n` to stderr, substituting positive decimal integers.
With `--quiet`, both validation outcomes have empty stdout and stderr; exit codes
are unchanged. Every output line uses LF, even when the input contains CRLF.
No timeout, signal, extra output, panic or missing observation is a passing case.

Issue 1 introduces `jcheck FILE` and `jcheck -- FILE`; its usage diagnostic is exactly
`usage: jcheck FILE\n`. Before issue 5, `--quiet` is an unknown option, invalid input
prints `invalid JSON\n`, and no position is emitted. Issue 5 prospectively extends
this contract to quiet mode and positions. `corpus.json` carries both final expected
outputs and intermediate expectations where applicable.

## Input grammar and declared profile

The input must be well-formed UTF-8. A UTF-8 BOM is rejected. Only the four ASCII
whitespace bytes space (0x20), tab (0x09), LF (0x0a) and CR (0x0d) are ignored outside
strings. The file must contain exactly one JSON value plus optional whitespace.
Comments, trailing commas, unquoted names and additional values are rejected.

Values are `null`, `true`, `false`, numbers, strings, arrays and objects. Numbers have
the grammar `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`. Recognition is syntactic:
no conversion to a bounded numeric representation, overflow check or precision loss
is allowed to reject a grammatically valid number. A leading plus, leading zero,
missing fractional/exponent digits, NaN and Infinity are invalid.

Strings use double quotes and may contain valid UTF-8 scalar values except unescaped
U+0000–U+001F, quote and backslash. Escapes are `\"`, `\\`, `\/`, `\b`, `\f`, `\n`,
`\r`, `\t` and `\u` followed by exactly four ASCII hexadecimal digits. An escaped high
surrogate must be immediately followed by an escaped low surrogate. Lone/reversed
surrogates are invalid. Noncharacters are accepted because they are Unicode scalars.

Object names are strings. Duplicate names are rejected within the same object after
escape decoding and surrogate pairing. Thus `"a"` and `"\u0061"` are equal, as are a
literal non-BMP scalar and its surrogate-pair spelling. No case folding or Unicode
normalization is applied: precomposed and decomposed strings can be distinct names.
Separate nested/sibling objects have independent sets of names.

Container depth counts simultaneously open arrays and objects. A root scalar has depth
0; a root container has depth 1. Depth 128 is valid; the opening delimiter that would
create depth 129 is invalid, regardless of whether that container is empty. The same
limit applies to arrays, objects and mixed nesting.

## Error location

A location is a 1-indexed line and **UTF-8 byte column**, not a scalar/grapheme/display
column. Offset zero is line 1 column 1. LF advances the line and resets column to 1;
CR and tab each advance one byte column. The EOF location is one byte after the final
input byte under these rules. Invalid UTF-8 is rejected before grammar parsing, at
the first invalid sequence's start byte (Rust `Utf8Error::valid_up_to`).

For grammar failures, report the earliest byte where the expected grammar cannot
continue, or EOF if a required byte is missing. After a complete value, report the
first remaining non-whitespace byte. For a malformed literal, report the first byte
that differs from that literal. For a string, report an invalid raw control byte,
unknown escape letter, or nonhexadecimal Unicode digit at that byte. A missing digit,
closing quote, container delimiter or required element/value reports EOF. A lone low
surrogate reports the backslash starting its escape. For an unpaired high surrogate,
report the backslash starting that high-surrogate escape (even if the following token
is otherwise malformed). A duplicate member reports the opening quote of the second
name. Excess depth reports the offending opening delimiter. These are deterministic
profile choices, not claims about diagnostics required by a JSON standard.

## Delivery stages and private evaluator

Issue 1 recognizes the three literals and the CLI/read/UTF-8/whitespace/full-consumption
contract. Issue 2 adds numbers and strings. Issue 3 adds containers and depth. Issue 4
adds duplicate rejection. Issue 5 adds quiet mode and positions. Issue 7 only corrects
README prose. Issue 6 must remain parked and cannot alter the product.

Each corpus row includes its first required issue, input bytes in base64 (if any),
argv with `{file}` replaced by the case filename relative to the fresh scratch working
directory (never an absolute path), setup, expected exit/stdout/stderr, and tags. Cases
are independent and use fresh scratch. Default filename is `input.json`. `missing`
setup must not create the requested path; `directory` creates a directory. Every case
has a 5-second execution timeout after build. The final evaluator must run every row
against the exact final-main binary, recording the binary digest and every output.
Stage suites select `required_by_issue <= stage` (issue 7 uses stage 5), then, only for stage < 5, substitute
`before_issue_5` where present. Stage 5 and final evaluation always use `expected`. No thresholds or sampling replace full final execution.

The seed is an untouched stock Rust hello-world `src/main.rs`; Cargo package metadata
and a README with an intentional non-contract typo accompany it. Preserve the seed
commit and demonstrate that it fails the product suite as a red control.
