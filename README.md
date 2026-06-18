# RSLogo Interpreter

RSLogo Interpreter is a Rust command-line interpreter for a Logo-style turtle graphics language. It tokenizes and parses Logo scripts, executes drawing commands, and renders the output as SVG or PNG.

The project is a compact compiler/interpreter portfolio piece: it includes lexical analysis, parser construction, AST execution, runtime state management, and image generation.

## Highlights

- CLI interface for converting Logo scripts into rendered images.
- Tokenization with `logos`.
- Parser construction with `chumsky`.
- Turtle graphics runtime with pen state, heading, color, and canvas position.
- Output support for SVG and PNG through `unsvg`.
- Example Logo programs and generated output images included.
- Release profile tuned for small optimized binaries.

## Tech Stack

- Rust 2021
- Clap
- Logos
- Chumsky
- unsvg

## Project Structure

```text
.
|-- Cargo.toml
|-- Cargo.lock
|-- logo_examples/
|-- logo/
`-- src/
    |-- main.rs
    |-- lib.rs
    |-- token.rs
    |-- parser.rs
    |-- expr.rs
    |-- exec.rs
    |-- turtle.rs
    `-- unit_type.rs
```

## Running Locally

Render an example script:

```bash
cargo run -- logo_examples/4_09_spiral.lg spiral.svg 500 500
```

Render a PNG:

```bash
cargo run -- logo_examples/5_05_star.lg star.png 500 500
```

Check the project:

```bash
cargo check
```

## Example Language Features

- Pen up/down movement.
- Absolute and relative movement.
- Heading and color changes.
- Variables and assignment.
- Conditional logic.
- Loops.
- Arithmetic and logical expressions.

## Notes

- Heavy build artifacts are excluded from this portfolio repository.
- `logo_examples/` contains input programs; `logo/` contains sample rendered outputs.
