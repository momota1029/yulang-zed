# Yulang for Zed

Edit Yulang scripts and Yumark manuscripts in `.yu` files. Tree-sitter supplies
syntax colors. The Yulang language server adds diagnostics, definitions, hover
types, completion, references and semantic colors for declarations and labels.

## Setup

1. Put `yulang-lsp` (on Windows, `yulang-lsp.exe`) on Zed's PATH or set
   its absolute path below. To build it from the
   [Yulang repository](https://github.com/momota1029/yulang), run
   `cargo build --locked --release -p yulang-lsp`. The binary is in `target/release`.
2. For a development checkout, install Rust via rustup, run
   `rustup target add wasm32-wasip2` and select this directory in
   [Install Dev Extension](https://zed.dev/docs/extensions/developing-extensions).
3. Open a trusted folder with a `.yu` file. Type `my id x = x` and `say(id 2)`
   on separate lines. Go to Definition on the second `id` should reach line 1.
   Change the call to `missing 2` to check diagnostics, then undo.
   For embedded chapters open the parent manuscript as well.

## Language server

The extension resolves `yulang-lsp` in the active worktree environment
and starts it over standard input and output with no arguments.
Remove any previous `["server"]` arguments when upgrading.
The executable is installed separately. An explicit command, arguments
and environment can still be set in Zed settings.

```json
{
  "lsp": {
    "yulang": {
      "binary": {
        "path": "/home/me/.local/bin/yulang-lsp"
      }
    }
  }
}
```

## Semantic Highlighting

Zed keeps tree-sitter highlighting and language-server semantic highlighting
as separate settings. For editing, prefer `"combined"` so tree-sitter colors
remain visible while Zed is waiting for refreshed language-server semantic
tokens:

```json
{
  "languages": {
    "Yulang": {
      "semantic_tokens": "combined"
    }
  }
}
```

Use `"full"` only when you want to inspect the language-server semantic colors
without the tree-sitter baseline underneath.
