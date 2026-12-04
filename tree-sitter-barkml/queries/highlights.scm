; Tree-sitter highlight captures for BarkML (standard capture names, also
; consumed by the Zed extension). Later patterns override earlier ones for
; the same node, so general rules come first.

; Comments
(line_comment) @comment
(block_comment) @comment

; Types
(primitive_type) @type.builtin
[
  "array"
  "table"
] @type.builtin

; Literals
(boolean) @boolean
(null) @constant.builtin
(integer) @number
(float) @number
(version) @constant
(version_requirement) @constant
(byte_string) @string.special
(symbol) @string.special.symbol

; Strings (fragments are hidden, so the delimiters share the node's style)
[
  (string)
  (single_quoted_string)
  (multiline_string)
  (f_string)
  (f_multiline_string)
  (escaped_brace)
] @string
(escape_sequence) @string.escape

; References (root-relative paths and f-string placeholders)
(reference (identifier) @variable)
(reference_field (identifier) @property)
(template_reference (identifier) @variable)
(template_field (identifier) @property)

; Names
(label) @label
(assignment name: (identifier) @variable)
(block name: (identifier) @function)

; Punctuation
[
  "="
  "."
] @operator
[
  ":"
  ","
] @punctuation.delimiter
[
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket
(interpolation ["{" "}"] @punctuation.special)
"!" @punctuation.special
