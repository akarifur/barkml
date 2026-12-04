; Comments annotate the item that follows them in the outline.
(line_comment) @annotation
(block_comment) @annotation

; Block identity is the name plus its ordered labels, so labels travel with
; the item as extra context.
(block
  name: (_) @name
  (block_label)* @context.extra) @item

(assignment name: (_) @name) @item
