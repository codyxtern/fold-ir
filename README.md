# fold-ir

A small constant-folding pass over a minimal SSA-like intermediate
representation, written in Rust. It exists to make folding rules easy to
inspect: the IR is plain text, the pass maps values to known constants, and
the output shows exactly which instructions survived.

## What it does

Given a program of `name = const N` and `name = op lhs rhs` instructions,
`fold-ir` evaluates binary operations whose operands resolve to constants and
rewrites the result as a `const` instruction. Later instructions see the
folded value, so chains collapse in one pass.

Before:

```text
a = const 2
b = add a 3
c = mul b 4
d = add c x
```

After:

```text
a = const 2
b = const 5
c = const 20
d = add 20 x
```

Operations with an unknown operand are left in place, with any known operands
substituted. Integer overflow and division by zero leave the instruction
unfolded.

## Algebraic identities

The pass also rewrites identities when an operand is an unknown value:

- `add` and `sub` with a right-hand `0` return the left operand.
- `add` with a left-hand `0` returns the right operand.
- `mul` with `1` returns the other operand; `mul` with `0` yields `0`.
- `div` with a right-hand `1` returns the left operand.

Aliases propagate through the value map, so rewritten results are substituted
into later instructions. Identity rewrites are counted separately from
constant folds.

Before:

```text
a = add x 0
b = mul a 1
c = add b y
```

After:

```text
c = add x y
```

## Install

Requires Rust 1.75 or newer.

```sh
cargo build --release
```

The binary is `target/release/fold-ir`.

## Usage

Read IR from a file or from standard input:

```sh
printf 'a = const 6\nb = mul a 7\n' | cargo run --quiet -- -
cargo run --quiet -- program.ir
```

The folded program goes to stdout; a one-line summary of constant folds and
identity rewrites goes to stderr.

## Layout

- `src/ir.rs` — IR types, text parser, and printer.
- `src/fold.rs` — the constant-folding pass and unit tests.
- `src/rules/` — algebraic identity rewrite rules.
- `src/lib.rs` — crate root.
- `src/main.rs` — command-line entry point.

## Tests

```sh
cargo test
```
