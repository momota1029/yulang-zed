# Yulang for Zed

Edit Yulang and Yumark in `.yu` files. Tree-sitter provides syntax highlighting,
matching brackets, indentation and the symbol outline. The language server adds
diagnostics, definitions, hover information, completion, references and semantic
colors for declarations and labels.

## Getting started

Open a trusted folder and create a `.yu` file. The extension looks for a
language server in this order.

1. An explicit `lsp.yulang.binary.path` in Zed settings. The extension passes
   through configured arguments and environment variables.
2. `yulang-lsp` on the worktree's PATH.
3. An automatically managed copy in Zed's extension work directory.

For the managed copy, the extension checks [Yulang releases](https://github.com/momota1029/yulang/releases)
on first use and at most once every 24 hours when starting the server. It
follows the CLI installer, including previews and skipping drafts and
`v0.1.*` releases. A new compiler or language server release can reach Zed
without an extension update. The grammar, outline and snippets ship with
the extension.

Zed downloads the archive for your platform and its `SHA256SUMS` file.
The extension verifies the archive before extracting just `yulang-lsp`.
It checks the cached executable on every launch. If an update fails,
the previous verified copy remains available. A missing or damaged copy
triggers a fresh installation attempt on the next launch. These downloads
leave your PATH unchanged.

Automatic installation covers Linux x86-64 with glibc, Windows x86-64,
and macOS on Intel and Apple Silicon. For an offline setup, install the CLI
archive on the machine where the project lives and put its `bin` directory
on PATH before opening Zed. You can also build `yulang-lsp` with
`cargo build --locked --release -p yulang-lsp` in the
[Yulang repository](https://github.com/momota1029/yulang).

If you previously configured `yulang server`, remove the old path and
`["server"]` arguments when switching to the standalone server.
To select an executable explicitly, use an absolute path in Zed settings.

```json
{
  "lsp": {
    "yulang": {
      "binary": { "path": "/home/me/.yulang/bin/yulang-lsp" }
    }
  },
  "languages": {
    "Yulang": { "semantic_tokens": "combined" }
  }
}
```

## Preview and synchronize LaTeX

For the [0.0.17 development release](https://github.com/momota1029/yulang-zed/releases/tag/v0.0.17),
unzip the source archive and follow [Development and checks](#development-and-checks)
to install the folder containing `extension.toml`. Install the LaTeX language
extension and open a trusted project. The [two-page example](https://github.com/momota1029/fuzukue/tree/v3.0.0-preview.14/examples/tex-sync)
includes a separate proof and a local style file.

Use [yulang-lsp preview.14 or later](https://github.com/momota1029/yulang/releases/tag/v0.2.0-preview.14)
and [Fuzukue v3 preview.14 or later](https://github.com/momota1029/fuzukue/releases/tag/v3.0.0-preview.14)
on the machine hosting the language server. If a previous language server
is on PATH, update it or set `lsp.yulang.binary.path` in Zed. For a custom
Fuzukue install set `FUZUKUE_SYNC_SERVER` to the absolute path to the
bundled `fuzukue-v3-server`. Keep its sibling tools and fonts in place.

Click **PDF プレビュー** above a `.tex` document to typeset the current
buffer with Yumark and open a temporary PDF in your default viewer.
Run it again to refresh. A unique enclosing manuscript supplies a split
chapter's context. This action creates no files in the project. Some LaTeX
commands and layout features can differ from TeX.

Click **同期** to create an adjacent `.yu` and map, then to reconcile
saved edits from either side. Save your changes first. A prompt lets you
resolve overlapping changes. Keep the map and generated files with the
Yumark source. The server also watches the inputs of open pairs after an
external change, including a pull. It keeps outgoing edits pending until
you synchronize. It never runs Git.

Enable `"code_lens": "on"` in editor settings to show both actions above
the document. They are also in the code actions menu (Ctrl+. or Cmd+.).
To follow TeX by notification only, set
`lsp.yulang.initialization_options.manuscriptFollow` to `"notify"`
or choose `"off"` to disable watching.

## Writing a manuscript

Type a prefix in a `.yu` file, accept the completion and use Tab to move
between fields. Begin each command on its own line.

| Prefix | Use |
| --- | --- |
| `ymarticle` | Create a parent manuscript with a title, author and first section. |
| `ymchapter` | Start a sibling file that emits a chapter. |
| `ymembed` | Insert the chapter from `chapter1.yu` at this point in the parent. |
| `ymheading` | Add a heading with a reference name. Choose a distinct name for each heading. |
| `ymcontents` | Insert an automatically sized table of contents. |
| `ymequation` | Add a numbered display equation with a reference name. |
| `ymtheorem` | Start a named theorem. |
| `ymproof` | Add a proof block with a closing square. |

Keep the parent open when editing a chapter so the server can diagnose the
chapter in the parent's context. This extension edits the source. The
[VS Code extension](https://github.com/momota1029/yulang/tree/main/apps/vscode)
also offers a live typesetting preview and PDF export.

## Development and checks

Install Rust via rustup, then run these commands in the extension checkout.

```sh
rustup target add wasm32-wasip2
cargo fmt --check
cargo test --locked
cargo build --release --locked --target wasm32-wasip2
```

Use [Install Dev Extension](https://zed.dev/docs/extensions/developing-extensions)
and select this checkout. Open a file with the following lines.

```yulang
my add x = x + 1
my id x = x

say(add 41)
say(missing 10)
```

The outline should list `add` and `id`. Go to Definition on the call to
`add` should reach line 1. Replacing `missing` with `id` should clear the
diagnostic. Expand `ymarticle` in a new file and check the blank lines around
`...`. To check reuse, restart Zed without a system language server and
with downloads disabled after the first successful automatic installation.

To test a release, download all four CLI archives and `SHA256SUMS` from
the same tag to one directory. Supply the version without the leading `v`.

```sh
YULANG_RELEASE_DIR=/path/to/downloads YULANG_RELEASE_VERSION=0.2.0-preview.2 \
  cargo test --locked unpack_release_servers -- --ignored
```

With the released CLI on PATH, run `python3 tools/check-snippets.py yulang`
to check the snippet defaults both as a standalone article and as a project
with an embedded chapter.
