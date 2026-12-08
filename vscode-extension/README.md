# BarkML for VS Code

Language support for [BarkML](https://github.com/akarifur/barkml) (`.bml`, `.barkml`): syntax
highlighting and editing configuration. No language server, completions, hover, or outline —
that is the Zed extension's territory; this is the flat, publishable VS Code path.

## What it provides

- Language registration (`.bml`, `.barkml`, id `barkml`)
- TextMate highlighting (`syntaxes/barkml.tmLanguage.json`), scoped `...barkml`
- Editing configuration (`language-configuration.json`): line/block comments, auto-close and
  surrounding pairs for `"`, `'`, `"""`, `{`, `[`, word pattern, block indentation

## Install for development

Open this directory in VS Code, then either:

- `F5` to launch the Extension Development Host (the pre-configured launch config, or a
  `./.vscode/launch.json` you add yourself), or
- `code --extensions-dir <temp> --disable-extension-updates .` — simpler: install the packaged
  `.vsix` for real use (`code --install-extension barkml-0.0.1.vsix`).

No `main` or activation code is needed; the language is contributed declaratively.

## Publishing

`npx @vscode/vsce package` produces `barkml-0.0.1.vsix`. The publisher field in `package.json`
is a placeholder (`your-publisher-id`) — set your marketplace publisher id there before
`npx @vscode/vsce publish`:

```sh
npx @vscode/vsce publish
```

Publishing itself is intentionally not scripted or automated here.

## Differences from Zed

Both extensions derive from the same tree-sitter grammar and highlight the same node set
(`tree-sitter-barkml/queries/highlights.scm`). Zed parses and is context-sensitive; this
TextMate grammar is flat, so a few captures land differently:

- Type position vs. value position: `null` anywhere is scoped as a constant
  (`constant.language.null.barkml`) rather than a primitive type (`support.type.primitive...`).
- A block name is scoped as `entity.name.function.barkml` only when the identifier is followed
  by an optional run of quoted-string block labels and `{`; otherwise it falls back to
  `variable.other.barkml` (like an assignment key or reference).
- An identifier followed by `.field` / `[selector]` is scoped as variable +
  `entity.name.property.barkml`; the base is always `variable.other.barkml`.
- `{`/`}` around the interpolation are `punctuation.definition.interpolation.barkml`;
  `{{`/`}}` inside an f-string stay plain string.
- Indentation is config-driven, not query-driven (`{`/`}`/`[`/`]` lines), like the Zed
  bracket rules.

## License

The extension glue in this directory is MIT-licensed (`LICENSE` here), matching the Zed
extension: the marketplace does not accept the repository's MIT-0 license. The grammar and the
`barkml` crate remain MIT-0.
