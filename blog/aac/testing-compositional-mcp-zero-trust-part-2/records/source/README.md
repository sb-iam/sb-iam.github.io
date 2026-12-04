# jcheck

A small local JSON validator demonstration.

```text
jcheck [--quiet] [--] FILE
```

Supply exactly one file path. If used, `--quiet` must come first.
Use `--` before a path that begins with `-`.

The file must be UTF-8 and contain exactly one JSON value: `null`, `true`,
`false`, a number, a double-quoted string, an array, or an object. Numbers are
checked for syntax without a magnitude or precision limit. Strings accept JSON
escapes and require escaped surrogates to form valid pairs. Arrays contain
comma-separated values. Objects contain comma-separated members with a quoted
string name, a colon, and a value. Both containers may be empty. Only space,
tab, LF, and CR are ignored outside strings. Up to 128 containers may be open
at once. A root container counts as one and scalars do not count toward the limit.

- Exit 0 writes `valid` to stdout.
- Exit 1 writes `invalid JSON at line L column C` to stderr for invalid content.
- Exit 2 writes `usage: jcheck [--quiet] FILE` to stderr for an invalid invocation or
  `error: cannot read input` to stderr if the file cannot be read.

Lines and UTF-8 byte columns start at 1. Only LF starts a new line.
`--quiet` suppresses output for exits 0 and 1. Exit 2 diagnostics are always shown.
