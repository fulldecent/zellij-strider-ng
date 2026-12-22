# Zellij Strider

[![Lint](https://github.com/fulldecent/zellij-strider-ng/actions/workflows/lint.yml/badge.svg)](https://github.com/fulldecent/zellij-strider-ng/actions/workflows/lint.yml) [![Build and test](https://github.com/fulldecent/zellij-strider-ng/actions/workflows/build-test.yml/badge.svg)](https://github.com/fulldecent/zellij-strider-ng/actions/workflows/build-test.yml)

A file list for the strider layout, and the filepicker other plugins call.

![Strider](screenshot.svg)

This is a [Zellij](https://zellij.dev/) plugin and supports Zellij 0.46 or newer.

## Upstream

This plugin compiles against `zellij-tile` 0.46.1. The stock strider plugin it follows is Zellij 0.46.1, commit [`af1cb35679f933382fd846325babe1a080508c5c`](https://github.com/zellij-org/zellij/commit/af1cb35679f933382fd846325babe1a080508c5c), at [`default-plugins/strider`](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/strider). Current released Zellij is 0.46.1. Unreleased `main` is [`d4dbd0aa3d5de689b466cd35e05f78411162cee0`](https://github.com/zellij-org/zellij/commit/d4dbd0aa3d5de689b466cd35e05f78411162cee0).

## Try it out

1. Select the latest wasm release and install to your plugins folder:

   ```sh
   name="com.github.fulldecent.zellij-strider-ng.wasm"
   base="https://github.com/fulldecent/zellij-strider-ng/releases/latest/download"
   mkdir -p ~/.config/zellij/plugins
   curl -fL -o ~/.config/zellij/plugins/"$name" "$base/$name"
   curl -fL -o ~/.config/zellij/plugins/"${name}.sigstore.jsonl" "$base/${name}.sigstore.jsonl"
   ```

   If you have the `gh` command, verify the file build attestation:

   ```sh
   gh attestation verify ~/.config/zellij/plugins/"$name" \
     -R fulldecent/zellij-strider-ng \
     --bundle ~/.config/zellij/plugins/"${name}.sigstore.jsonl"
   ```

2. Point both aliases at that file. The [strider alias](https://zellij.dev/documentation/strider-alias.html) is the file list in the strider layout. The [filepicker alias](https://zellij.dev/documentation/filepicker-alias.html) is the same plugin, opened by a pipe when another plugin or the command line asks for a path. Keep `cwd "/"` on the filepicker. Zellij also sends `caller_cwd`, and `caller_cwd` wins.

   ```kdl
   plugins {
       strider location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-strider-ng.wasm"
       filepicker location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-strider-ng.wasm" {
           cwd "/"
       }
   }
   ```

   A running session keeps the wasm and the aliases it loaded at startup. Open a new session after changing them. `zellij --layout strider` uses the `strider` alias.

3. To open the file list once, without the alias:

   ```sh
   zellij --layout-string 'layout {
       pane size=1 borderless=true {
           plugin location="tab-bar"
       }
       pane size="20%" {
           plugin location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-strider-ng.wasm"
       }
       pane
       pane size=1 borderless=true {
           plugin location="status-bar"
       }
   }'
   ```

   Grant Read Application State, Change Application State, Full Hd Access, Open Files, Open Terminals Or Plugins, Read Cli Pipes, and Message And Launch Other Plugins when Zellij asks. The first directory can list before that grant. Opening another directory, a file, or a terminal asks again if the grant is still missing.

## Usage

The pane title is the breadcrumb: `Files`, `Files > Find`, `Files > Pick`, or `Files > Computer`. The same words are not drawn again inside the pane. The find field is labeled `Find:`. `/` is not find. `/` returns to the directory Zellij opened, which is the stock strider key.

Key names are `ENTER`, `ESC`, and `^C`. A key and its label are one control. Click either one. On a narrow row the bar drops labels longer than four letters, then drops the remaining labels and keeps the keys. The strider layout gives this pane about a fifth of the screen, so the later keys leave the row first.

| Key | What it does |
| --- | --- |
| `ENTER`, `TAB`, or `→` | Open the selection. A directory changes folder. A file opens in an editor, or answers the filepicker. With nothing selected, a filepicker returns the current directory and a browser opens a terminal there. |
| `↑` and `↓` | Move the selection. The scroll wheel does the same. |
| `←` | Parent directory. On Windows, the parent of a drive root is the computer list. |
| `^C` | Clear the find text, or move to the parent when that text is empty. |
| `ESC` | Leave the computer list, clear the find text, or clear the selection. |
| `/` | Return to the directory Zellij opened. |
| `^E` | Show or hide names that start with `.` |
| Typing | Filter the current directory. `..` as the whole find text moves to the parent. |

A click selects a row. A second click on that row opens it. Hover moves the selection.

### Filepicker

Zellij loads the `filepicker` alias with a private pipe named `filepicker`. This plugin answers on a pipe named `filepicker_result`. The arguments are the ones from the request. The payload is the path as text. The plugin then closes.

A request from another plugin is answered to that plugin's id. A request from the command line blocks that pipe until the path is chosen, writes the path, and unblocks the pipe.

`open_directly true` does not send a reply. The chosen path opens in place of this pane, and this pane closes.

Enter on a directory still changes folder. Enter on a file sends that file. Enter with no selection sends the directory that is open.

### Configuration

| Key | Meaning |
| --- | --- |
| `caller_cwd` | Start in this directory. Zellij adds it when the alias itself sets `cwd`. It wins over `cwd`. |
| `cwd` | Start here when `caller_cwd` is absent. The stock filepicker alias sets this to `/`. |
| `show_hidden_files` | `true` lists names that start with `.`. The default hides them. |
| `close_on_selection` | `true` opens the chosen path in place of this pane. |

Symlinks are skipped. Sizes use decimal units: `1500` bytes is `1.5 kB`. A backslash is a separator on Windows and a normal character on Unix. A control character in a name is drawn as a replacement character, and the opened path keeps the original characters. An active find is rebuilt when the directory listing changes.

Changing a folder needs Full Hd Access. The host lists that folder and sends `FileSystemUpdate`. Listing the directory Zellij opened uses `scan_host_folder` and does not need that permission. Opening a file needs Open Files. Opening a terminal needs Open Terminals Or Plugins. The pane title needs Change Application State, and the title is not cached before that grant. A filepicker reply needs Message And Launch Other Plugins, or Read Cli Pipes when the request came from the command line. Read Application State is what lets a mode update supply the theme.

## Development

Build and test:

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo test --locked --target "$(rustc -vV | sed -n 's/^host: //p')"
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

`cargo test` runs the Rust tests in `src/`. [tests/snapshot.sh](tests/snapshot.sh) builds the release wasm, runs every script in [shots/](shots/), and exits non-zero unless those bytes match the committed `shots/*.ansi.txt` files. SVG is traced. `diff` does not compare it. The picture is committed as [screenshot.svg](screenshot.svg) at the repository root.

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo install zellij-plugin-snapshot --version 0.2.2 --locked
sh tests/snapshot.sh
```

The host is [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) 0.2.2. Install that published crate once. `[dependencies]` would compile it into the plugin wasm.

`tests/snapshot.sh` passes `--target wasm32-wasip1`. [.cargo/config.toml](.cargo/config.toml) selects that target for a plain `cargo build`. The flag keeps the snapshot build on the plugin wasm if that default is removed.

```sh
npx prettier@latest --check . --write
npx markdownlint-cli@latest "**/*.md" --fix
```

### Releases

Use `fix:`, `feat:` or `BREAKING CHANGE:` in your commit messages. When you push commits to `main`, the release workflow will create a pull request which bumps the version and kicks off a release when you merge.

The [release workflow](.github/workflows/release.yml) uses Release Please's `rust` release type. That pull request bumps the version in [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock). The package name is `plugin`. `include-component-in-tag: false` keeps the tag `vMAJOR.MINOR.PATCH`. A tag shaped `plugin-v1.2.3` does not pass the publish step.

The first release is 1.0.0. Put `Release-As: 1.0.0` in the footer of the feature commit. Release Please uses the newest footer of that form and does not bump past it for older commits in the same release. With no prior release, the rust strategy would otherwise open 0.1.0.

The released binary is named `com.github.fulldecent.zellij-strider-ng.wasm`. [Build and test](.github/workflows/build-test.yml) builds and tests that wasm, then attests and uploads it. The release also includes `com.github.fulldecent.zellij-strider-ng.wasm.sigstore.jsonl`.

In GitHub repository settings, under Actions, General, Workflow permissions, select read and write permissions and check "Allow GitHub Actions to create and approve pull requests". Under General, Releases, enable release immutability. Attestations are available for public repositories. Private repositories require GitHub Enterprise Cloud.

Publishing requires a merge commit of an `autorelease: pending` pull request, not a squash. Merge that pull request only after the feature it releases is on `main`.

`v0.0.0` is the template commit [4678bcb](https://github.com/fulldecent/zellij-strider-ng/commit/4678bcbcf5f33ac5ada0cd3084b0de86d67ee116). That tag sits on the commit that stays out of the next release. A tag on the only feature commit makes Release Please see zero commits and skip the pull request.

## Project scope

This plugin is the strider alias and the filepicker alias.

In scope:

- A directory list, find, hidden names, and the parent, root, and computer moves from the built-in strider plugin
- Opening a file in an editor and a directory in a terminal
- The filepicker pipe, including a command-line pipe and `open_directly`
- Windows drive letters and the computer list, following the built-in path rules

Out of scope:

- Replacing `zellij:link`, which is the bars plugin opening a path that was clicked in a pane
- A separate find mode on `/`. That key returns to the directory Zellij opened.

## References

1. A popup puts its breadcrumb in the pane title. Key names are `ENTER`, `ESC`, and `^C`. Button labels are title case. These rules are in Zellij Style Guide Next Generation, taken from [zellij-status-bar-ng 1.1.1](https://github.com/fulldecent/zellij-status-bar-ng), [zellij-compact-bar-ng 0.2.1](https://github.com/fulldecent/zellij-compact-bar-ng), and [zellij-tab-bar-ng 0.2.1](https://github.com/fulldecent/zellij-tab-bar-ng).
1. This project is built based on [best practices documented in zellij-plugin-template](https://github.com/fulldecent/zellij-plugin-template), commit [6a1d5df](https://github.com/fulldecent/zellij-plugin-template/commit/6a1d5df22e60ee122dcb98982b791361e12a5164), which is past release 0.5.0. The copy of that tree in this repository is commit [4678bcb](https://github.com/fulldecent/zellij-strider-ng/commit/4678bcbcf5f33ac5ada0cd3084b0de86d67ee116).
1. The file list and the filepicker reply follow the built-in strider plugin in Zellij 0.46.1. The source is [`default-plugins/strider` at v0.46.1](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/strider). The alias contracts are [Strider](https://zellij.dev/documentation/strider-alias.html) and [Filepicker](https://zellij.dev/documentation/filepicker-alias.html).
1. We use a workaround so that rustup works without replacing your system Rust programs ([issue](https://github.com/rust-lang/rustup/issues/5025#issuecomment-6869331794)).
1. Render snapshots follow [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) 0.2.2.
1. This project is released under the [MIT license](./LICENSE.md).
