# Changelog

## Unreleased

- The file list follows the built-in strider plugin in Zellij 0.46.1. Typing filters the directory. `/` returns to the directory Zellij opened. Enter opens a directory, a file, or a terminal.
- A private `filepicker` pipe answers `filepicker_result` with the same arguments and the chosen path, then closes. `open_directly true` opens the path in place of this pane.
- The `strider` and `filepicker` aliases both load this plugin. `caller_cwd` wins over the alias `cwd`.
- A control character in a name is drawn as a replacement character. The opened path keeps the original characters. A backslash in a Unix name stays a backslash. An active find is rebuilt when the directory listing changes.
