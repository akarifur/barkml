("[" @open
  "]" @close)

("{" @open
  "}" @close)

; `"` and `""` also occur as content inside `"""` bodies, so only the
; triple-quote token pairs up.
("\"\"\"" @open
  "\"\"\"" @close
  (#set! rainbow.exclude))
