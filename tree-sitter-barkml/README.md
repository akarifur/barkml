# tree-sitter-barkml

[Tree-sitter](https://tree-sitter.github.io/tree-sitter/) grammar for
[BarkML](https://github.com/akarifur/barkml), maintained in the BarkML repository so that
`cargo test` exercises it. It powers editor support (the [Zed extension](../zed-extension) and,
via the standard `queries/` files, other editors) and is a foundation for future tooling.

The hand-written parser in `barkml`'s `src/syn` remains the specification. This grammar is for
editors: it is error-recovering, so a document with mistakes still produces a tree that can be
highlighted, outlined and indented.

## Parity policy

**Every document the Rust syntax parser accepts parses here with zero `ERROR`/`MISSING`
nodes.** `cargo test` enforces this (`tests/conformance.rs`) over the corpus, the `test/valid/`
snippets and the repository's `examples/`.

The reverse is deliberately *not* guaranteed. Tree-sitter is context-aware and error-recovering,
so it is lenient exactly where the logos lexer is strict. Known divergences:

| Input | Rust (`src/syn/lexer.rs`, `parser.rs`) | tree-sitter |
|---|---|---|
| `x =5` | `=5` lexes as `Require` (L249-253) → error | `=` then `5` — accepted |
| `floating:f32 = 3.14` | `:f32` lexes as `SymbolIdentifier` (L241) → error | type annotation — accepted |
| `#` alone / comment at EOF without newline | `LineComment` regex needs `[^\n\r]+[\n\r]` (L255) → error | comment — accepted |
| Whitespace inside f-string placeholders (`f"{ x }"`, `f"{x[ 0 ]}"`) | hand-rolled reader rejects | extras allowed — accepted |
| Whitespace class | `[ \t\f\r\n]` only | `\s` (Unicode) |
| Commas | decorative everywhere, including selectors | same (`repeat(choice(x, ','))`) |
| Empty or mixed selectors (`app[]`, `app["a", 0]`) | "empty selector" / "cannot mix" errors | clean tree |
| Signed or suffixed indices (`items[-1]`, `items[0u8]`) | `WrongSelector` error | `(selector index: (integer))` |
| `\u{110000}` (not a Unicode scalar) | `InvalidEscape` error | lexically valid `escape_sequence` |
| Comments between a name and `=`/labels/`{` (`c /* x */ = 1`) | error (comments only attach before statements and values) | extras — accepted |
| Any invalid document | structured diagnostic | `ERROR`/`MISSING` nodes, still highlights |

Semantic rules (duplicate declarations, type compatibility, reference resolution, label types)
are not in the grammar by design: they are not syntax.

Two quirks of the Rust lexer that the corpus works around rather than encodes: `\u{10FFFF}` (six
hex digits) is rejected although the README allows 1-6, and underscores in float literals match
the regex but fail to parse.

## Grammar

`grammar.js` is the only authored artifact; `src/parser.c` is generated and **committed** because
Zed compiles it directly and never runs `tree-sitter generate`.

- Reserved words reproduce the logos keyword priority with tree-sitter's `reserved` word sets:
  `identifier` never matches a keyword, including the reserved-but-unused `section`, `block`,
  `module`, `use` and `as`. Labels (`!string`) and f-string placeholder paths (`f"{string.x}"`)
  use the empty set because the Rust readers there accept keywords.
- Strings need no external scanner: `token.immediate` fragments keep whitespace and comments out
  of string bodies; `"""` always wins over `""`/`"` by longest match.
- Commas are decorative (`repeat(choice(x, ','))`), mirroring the Rust parser.
- Newlines are not significant; `extras` are whitespace and comments.

### Node types

| Node | Shape / fields | Rust AST |
|---|---|---|
| `source_file` | `statement*` | root module |
| `assignment` | `label?`, `name:`, `type: value_type?`, `value:` | `Statement::Assign` |
| `block` | `label?`, `name:`, `block_label*`, `statement*` | `Statement::Block` |
| `label` | `!` + `identifier` | `Metadata::label` |
| `block_label` | `string`, `single_quoted_string` or `multiline_string` | block labels |
| `value` | `label?` + one of the value nodes below | `Value` with metadata |
| `value_type` | `primitive_type`, `array_type` or `table_type` | `ValueType` |
| `array_type` | `'array' '[' value_type* ']'` | `ValueType::Array` |
| `table_type` | `'table' '{' table_type_entry* '}'` | `ValueType::Table` |
| `table_type_entry` | `key:`, `type:` | table type field |
| `array` | `value*` | `Data::Array` |
| `table` | `table_entry*` | `Data::Table` |
| `table_entry` | `key:`, `type: value_type?`, `value:` | table field |
| `integer` | optional `integer_suffix` child | `Data::*` integer kinds |
| `float` | optional `float_suffix` child | `Data::*` float kinds |
| `version`, `version_requirement` | single tokens | `Data::Version`, `Data::Require` |
| `boolean`, `null`, `byte_string`, `symbol` | single tokens | `Data::Bool`, `Null`, `Bytes`, `Symbol` |
| `string`, `single_quoted_string`, `multiline_string` | `escape_sequence` children (fragments hidden) | `Data::String` |
| `f_string`, `f_multiline_string` | `escape_sequence`, `escaped_brace`, `interpolation` | `Data::Template` |
| `interpolation` | `{` `template_reference` `}` | `TemplatePart::Placeholder` |
| `template_reference` | `identifier` + `template_field`* / `template_selector`* | placeholder segments |
| `reference` | `identifier` + `reference_field`* / `selector`* | `Data::Reference` |
| `reference_field` | `.` `identifier` | `Segment::Id` |
| `selector` | `key: string`* or `index: integer`* | `Segment::Key`, `Segment::Index` |
| `line_comment`, `block_comment` | extras | `Metadata::comment` |

`statement` and `comment` are supertypes: they group their subtypes for queries but do not
appear in the tree. Field names on `assignment`, `block` and `table_entry` map onto the Rust
AST fields of the same names.

## Development

Requirements: Node (for the pinned CLI), a C compiler, Rust.

```sh
cd tree-sitter-barkml
npm install                                  # tree-sitter-cli@0.27.2 (pinned; generated C differs by version)
npm run generate                             # tree-sitter generate --abi 15
npm test                                     # tree-sitter test (corpus in test/corpus/)
tree-sitter parse ../examples/example.bml    # --quiet exits non-zero on ERROR/MISSING
cargo test                                   # from the repo root: builds the grammar and runs the conformance tests
```

`--abi 15` is the newest ABI the pinned CLI supports and is accepted by Zed's runtime. CI
regenerates `src/` and fails if the committed files differ, so run `npm run generate` and commit
`src/` after every grammar change.

`test/corpus/04-errors.txt` documents error recovery (`:error` cases assert that errors exist, not
a particular tree). `05-examples.txt` mirrors `examples/`; the conformance test fails if they
diverge.

## License

MIT-0, like the rest of the repository (see the root `LICENSE`).
