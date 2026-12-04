/**
 * @file BarkML grammar for tree-sitter
 * @license MIT-0
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

export default grammar({
  name: 'barkml',

  // Newlines are not significant; comments may appear between any two tokens.
  extras: $ => [/\s/, $.comment],

  word: $ => $.identifier,

  // Mirrors the keyword priority of the logos lexer (src/syn/lexer.rs): a
  // keyword never lexes as an identifier, including the reserved-but-unused
  // `section`/`block`/`module`/`use`/`as`. Labels and placeholder paths use
  // the empty `none` set because the hand-rolled readers there accept
  // keywords (`!string`, `f"{string.x}"` are valid BarkML).
  reserved: {
    keywords: $ => [
      'null', 'bool', 'string', 'int', 'uint',
      'i8', 'i16', 'i32', 'i64', 'i128',
      'u8', 'u16', 'u32', 'u64', 'u128',
      'float', 'f32', 'f64', 'bytes', 'version', 'require',
      'label', 'symbol', 'array', 'table',
      // Reserved but unused: lexed as keywords and never accepted.
      $._removed_keyword,
      'true', 'false',
    ],
    none: $ => [],
  },

  supertypes: $ => [$.statement, $.comment],

  rules: {
    source_file: $ => repeat($.statement),

    // [label] key [":" type] "=" [label] value
    statement: $ => choice($.assignment, $.block),

    assignment: $ => seq(
      optional($.label),
      field('name', $._key),
      optional(seq(':', field('type', $.value_type))),
      '=',
      field('value', $.value),
    ),

    // [label] key ["label"...] "{" statement... "}"
    block: $ => seq(
      optional($.label),
      field('name', $._key),
      repeat($.block_label),
      '{',
      repeat($.statement),
      '}',
    ),

    block_label: $ => $._literal_string,

    label: $ => seq('!', reserved('none', $.identifier)),

    _key: $ => choice($.identifier, $._literal_string),
    _literal_string: $ => choice($.string, $.single_quoted_string, $.multiline_string),

    // Types
    value_type: $ => choice($.primitive_type, $.array_type, $.table_type),

    primitive_type: $ => choice(
      'string', 'int', 'i8', 'i16', 'i32', 'i64', 'i128',
      'uint', 'u8', 'u16', 'u32', 'u64', 'u128',
      'float', 'f32', 'f64', 'bool', 'bytes', 'version', 'require',
      'label', 'symbol', 'null',
    ),

    array_type: $ => seq('array', '[', repeat(choice($.value_type, ',')), ']'),

    table_type: $ => seq('table', '{', repeat(choice($.table_type_entry, ',')), '}'),

    table_type_entry: $ => seq(
      field('key', $._key),
      ':',
      field('type', $.value_type),
    ),

    // Values. Commas are decorative: the Rust parser skips any number of them.
    value: $ => seq(
      optional($.label),
      choice(
        $.integer,
        $.float,
        $.version,
        $.version_requirement,
        $.string,
        $.single_quoted_string,
        $.multiline_string,
        $.f_string,
        $.f_multiline_string,
        $.byte_string,
        $.symbol,
        $.boolean,
        $.null,
        $.array,
        $.table,
        $.reference,
      ),
    ),

    array: $ => seq('[', repeat(choice($.value, ',')), ']'),

    table: $ => seq('{', repeat(choice($.table_entry, ',')), '}'),

    table_entry: $ => seq(
      field('key', $._key),
      optional(seq(':', field('type', $.value_type))),
      '=',
      field('value', $.value),
    ),

    // Root-relative reference: head ('.' ident | selector)*. Right-associative
    // so `[a [0]]` is the reference `a[0]` inside an array, as in the Rust
    // parser, which keeps consuming selectors after the head.
    reference: $ => prec.right(1, seq(
      $.identifier,
      repeat(choice($.reference_field, $.selector)),
    )),

    reference_field: $ => seq('.', $.identifier),

    selector: $ => seq(
      '[',
      repeat(choice(',', field('key', $._literal_string), field('index', $.integer))),
      ']',
    ),

    boolean: $ => choice('true', 'false'),

    null: $ => 'null',

    // Numbers, versions, requirements (ported verbatim from the logos regexes)
    integer: $ => seq(
      /[+-]?(0x[0-9a-fA-F][0-9a-fA-F_]*|0o[0-7][0-7_]*|0b[01][01_]*|[0-9][0-9_]*)/,
      optional($.integer_suffix),
    ),

    integer_suffix: $ => token.immediate(/(i128|i64|i32|i16|i8|u128|u64|u32|u16|u8)/),

    float: $ => seq(
      /[+-]?[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9][0-9_]*)?/,
      optional($.float_suffix),
    ),

    float_suffix: $ => token.immediate(/(f64|f32)/),

    version: $ => /([0-9]+\.){2}[0-9]+([-A-Za-z0-9.+]+)?/,

    version_requirement: $ => /(=|~|\^|>|<|<=|>=)[0-9]+(\.[0-9]+(\.[0-9]+(-[a-z0-9]+(\+[a-z0-9]+)?)?)?)?/,

    byte_string: $ => /b'[-A-Za-z0-9+/]*={0,3}'/,

    symbol: $ => /:[a-zA-Z][a-zA-Z0-9_/-]*/,

    // Strings. `token.immediate` keeps extras (whitespace, comments) out of
    // string bodies; `"""` always wins over `""`/`"` by longest match.
    string: $ => seq(
      '"',
      repeat(choice($.escape_sequence, $._string_fragment)),
      token.immediate('"'),
    ),

    _string_fragment: $ => token.immediate(prec(1, /[^"\\\n]+/)),

    single_quoted_string: $ => seq(
      "'",
      repeat(choice($._lenient_escape, $._sq_fragment)),
      token.immediate("'"),
    ),

    // Single-quoted strings keep their historical lenient escaping.
    _sq_fragment: $ => token.immediate(prec(1, /[^'\\]+/)),

    _lenient_escape: $ => token.immediate(/\\./),

    multiline_string: $ => seq(
      '"""',
      repeat(choice($.escape_sequence, $._ml_fragment, token.immediate('""'), token.immediate('"'))),
      token.immediate('"""'),
    ),

    _ml_fragment: $ => token.immediate(prec(1, /[^"\\]+/)),

    escape_sequence: $ => token.immediate(/\\["\\nrtbf]|\\u\{[0-9a-fA-F]{1,6}\}/),

    f_string: $ => seq('f"', repeat($._fstring_part), token.immediate('"')),

    f_multiline_string: $ => seq(
      'f"""',
      repeat(choice($._fstring_part, token.immediate('""'), token.immediate('"'))),
      token.immediate('"""'),
    ),

    // Inside f-strings, `{` starts a placeholder, `{{`/`}}` are literal braces,
    // and a lone `}` is not a token (ERROR), as in the Rust reader. The braces
    // are ordinary tokens, so whitespace and comments are tolerated around the
    // placeholder path (the Rust reader is stricter; see README).
    _fstring_part: $ => choice(
      $.escape_sequence,
      $._f_fragment,
      $.escaped_brace,
      $.interpolation,
    ),

    _f_fragment: $ => token.immediate(prec(1, /[^"\\{}]+/)),

    escaped_brace: $ => choice(token.immediate('{{'), token.immediate('}}')),

    interpolation: $ => seq('{', $.template_reference, '}'),

    // Placeholder paths accept keywords and single-quoted selectors.
    template_reference: $ => seq(
      reserved('none', $.identifier),
      repeat(choice($.template_field, $.template_selector)),
    ),

    template_field: $ => seq('.', reserved('none', $.identifier)),

    template_selector: $ => seq(
      '[',
      repeat(choice(',', $.single_quoted_string, $.integer)),
      ']',
    ),

    identifier: $ => /[a-zA-Z][a-zA-Z0-9_-]*/,

    // Exists only so the reserved-but-unused keywords above are a real token.
    _removed_keyword: $ => token.immediate(/section|block|module|use|as/),

    comment: $ => choice($.line_comment, $.block_comment),

    line_comment: $ => /#[^\n\r]*/,

    block_comment: $ => /\/\*[^*]*\*+([^/*][^*]*\*+)*\//,
  },
});
