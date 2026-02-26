# calc-cli

A terminal calculator written in Rust with equation visualization and ASCII graphing.

## Features

**Arithmetic**
- Full expression evaluation: `+`, `-`, `*`, `/`, parentheses, unary minus
- Recursive descent parser with correct operator precedence
- Multiline input: open parens or trailing operators automatically continue on the next line

**Equation Visualization** (`viz`)
- Toggle with `viz`, `viz on`, or `viz off`
- Shows a box-drawing ASCII parse tree of the expression
- Step-by-step reduction showing each operation evaluated in order
- Color-coded operators and numbers

**Graphing** (`graph <expr>`)
- Plot any f(x) expression as an ASCII chart in the terminal
- Auto-scales axes based on function output
- Axis lines with box-drawing characters and labeled ranges
- Customizable x-range and chart dimensions

```
graph x * x                       # default: x in [-10, 10], 70x25
graph x * x - 3 * x + 2 -5 5     # custom x range
graph x * x -5 5 80 30            # custom range + size
```

**Terminal UX**
- Colored output (cyan prompt, green results, red errors)
- Line editing and history via rustyline
- Graceful multiline continuation with `.. ` prompt

## Install

```
cargo build --release
```

Binary lands at `target/release/calc-cli`.

## Usage

```
$ ./target/release/calc-cli
calc-cli: full arithmetic calculator
Supports +, -, *, /, parentheses, and unary minus.
Type 'viz' to toggle equation visualization mode.
Type 'graph <expr>' to plot f(x)
Type 'quit' to exit.

> 3 + 5 * 2
= 13

> (10 + 5)
..   * 2
= 30

> viz on
Visualization mode ON

> (3 + 5) * 2
  Tree:
    *
    +-- +
    |   +-- 3
    |   +-- 5
    +-- 2

  Steps:
    1.  (3 + 5) * 2
    2.  8 * 2
    3.  16

= 16

> graph x * x - 4
```

## Tests

```
cargo test
```

55 tests covering tokenization, parsing, evaluation, multiline detection, AST construction, visualization, graphing, and edge cases.

## License

MIT
