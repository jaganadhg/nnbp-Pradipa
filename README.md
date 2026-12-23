# Pradipa

Pradipa ("lamp", a working name) is a small language for writing the structures of
Navya-Nyāya precisely. You say what resides where and by which relation, and the compiler
checks it against the rules of the book.

```python
substance pot
universal potness

potness in pot by inherence

cognition "a pot":
    qualificand: pot
    qualifier: potness
    relation: inherence
```

For this program it draws the cognition and describes it:

```
[ potness ]  qualifier
     |       inherence
[   pot   ]  qualificand
a cognition whose qualificand is pot, whose qualifier is potness, and whose relation is inherence.
```

It can also state absences, inferences, causes and doubts, and it says what delimits what:

```python
no pot in ground by contact
pot is not cloth

inference "fire on the mountain":
    subject: mountain
    probandum: fire by contact
    reason: smoke by contact
```

The 53 lessons in the playground introduce the language one Text at a time. Each shows our
English explanation, an exercise with a hint, and the Sanskrit of the Text.
[examples/inference.pdp](examples/inference.pdp) is a longer program.

## Source

The concepts come from *Navya-Nyāya-Bhāṣā-Pradīpa*, Texts 1-53, as presented in Ujjwala
Jha's *A Primer of Navya Nyāya Language and Methodology*, pp. 19-135. Rule messages cite the
Text and page.

The Sanskrit is in [web/sanskrit.js](web/sanskrit.js), typed from the scanned pages. The top of
that file lists the printing errors we corrected.

## Build

You need Rust 1.86 or later through [rustup](https://rustup.rs),
[uv](https://docs.astral.sh/uv/) to serve the playground, and one more tool:

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

## Command line

```sh
cargo run -- examples/book.pdp          # messages, diagrams and descriptions
cargo run -- --json examples/book.pdp   # the same as JSON, for other programs
```

It exits with 1 if the program has errors and 2 if the file cannot be read.

## Playground

```sh
./build-web.sh
uv run --no-project python -m http.server -b 127.0.0.1 -d web 8000
```

Open <http://localhost:8000>. The compiler runs in the browser, so your code stays on your
computer. Each push to `main` on GitHub runs the tests and publishes the playground at
<https://jaganadhg.github.io/nnbp-Pradipa/>.

## Tests

```sh
cargo test
cargo build && ./build-web.sh && node --test tests/web.mjs
```

## Limits so far

- It does not read ordinary sentences and uses no AI model.
- In an inference, it does not check that the probandum is wherever the reason is.
- It has no variables, functions or loops.
- It cannot represent a mistaken cognition.
- It checks that a structure is well formed. It cannot check that it is true.
