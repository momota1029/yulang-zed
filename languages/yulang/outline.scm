(binding_decl
  ["my" "our" "pub"] @context
  name: (identifier) @name) @item

(function_header
  ["my" "our" "pub"] @context
  name: (identifier) @name) @item

; The shallow grammar also uses value_binding_decl for record entries.
; Only include declarations that have a scope keyword.
(value_binding_decl
  ["my" "our" "pub"] @context
  name: (identifier) @name) @item

(field_binding_decl
  (identifier) @context
  field: (dot_field) @name) @item

; In a named heading the label may be parsed as a call head when
; the first word of the heading is also a Latin identifier.
(source_file
  (operator) @_heading . (colon) .
  [(identifier) (keyword)] @name @item
  (#match? @_heading "^#+$"))

(source_file
  (operator) @_heading . (colon) .
  (function_call function: (identifier) @name @item)
  (#match? @_heading "^#+$"))
