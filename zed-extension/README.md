# BarkML for Zed

Language support for [BarkML](https://github.com/akarifur/barkml) (`.bml`, `.barkml`): syntax
highlighting, outline, bracket matching and auto-indentation. It is configuration only — every
feature is a tree-sitter query over the grammar in [`tree-sitter-barkml/`](../tree-sitter-barkml),
which Zed compiles from the committed `src/parser.c`.

## Install for development

The grammar entry in `extension.toml` points at a local `file://` clone of this repository and
checks out `rev = "main"`, so the grammar directory must exist in that revision: commit
`tree-sitter-barkml/` first, then in Zed run `zed: install dev extension` and select this
directory. Reinstall after changing queries or the grammar. Logs: `zed --foreground`.

To use it from a checkout on another machine, point `repository` at your clone.

## Publishing

Before submitting to the [extensions repository](https://github.com/zed-industries/extensions),
switch the grammar source to GitHub and pin a commit that contains the grammar:

```toml
[grammars.barkml]
repository = "https://github.com/akarifur/barkml"
path = "tree-sitter-barkml"
rev = "<sha>"
```

The registry entry uses `extension_path = "zed-extension"`.

## License

The extension glue in this directory is MIT-licensed (`LICENSE` here). The Zed registry does not
accept the repository's MIT-0 license, which still covers the grammar and the `barkml` crate.
