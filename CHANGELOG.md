# Changelog

## [1.1.1](https://github.com/fulldecent/zellij-strider-ng/compare/v1.1.0...v1.1.1) (2026-12-22)


### Bug Fixes

* measure names by grapheme width ([fe513ca](https://github.com/fulldecent/zellij-strider-ng/commit/fe513cab565c28c9e6b7f5c2f47b82830ac858fb))
* measure names by grapheme width ([7036509](https://github.com/fulldecent/zellij-strider-ng/commit/7036509efdf504d20e531147eb050766212e0db4))
* measure row layout by grapheme width ([fb5511e](https://github.com/fulldecent/zellij-strider-ng/commit/fb5511ed3e02eb8751cfef150a35945b3e8f004e))

## [1.1.0](https://github.com/fulldecent/zellij-strider-ng/compare/v1.0.0...v1.1.0) (2026-12-02)


### Features

* attest the download URL and the latest manifest ([f954c88](https://github.com/fulldecent/zellij-strider-ng/commit/f954c88f5f565c1fb9e31413f5096673752719f6))


### Bug Fixes

* guard draft recovery against the wrong release ([918ff6f](https://github.com/fulldecent/zellij-strider-ng/commit/918ff6f7da88ee17ed94a34a7181d3c7c3726fb0))
* make the latest reference a valid resource descriptor ([8a99588](https://github.com/fulldecent/zellij-strider-ng/commit/8a9958841f57ca5b3f45d3f10b90d35eb93b8fb3))
* page through stored bundles and keep a valid draft ([c96a7de](https://github.com/fulldecent/zellij-strider-ng/commit/c96a7de5d2742c44fbdec2487c5f444530151e74))
* publish a recovered draft on the verified commit ([366b59d](https://github.com/fulldecent/zellij-strider-ng/commit/366b59d8edcca962fbc2dff77aed97aba9ee1aba))
* publish a verified draft and delete a broken one ([c6f8485](https://github.com/fulldecent/zellij-strider-ng/commit/c6f84853d057863c02e3e6278d9fa86647a17a0b))
* publish the release before storing its attestations ([0aa9ae5](https://github.com/fulldecent/zellij-strider-ng/commit/0aa9ae5b376851716f9f59be8d54b2bf5a755fad))
* recover a draft before its tag exists ([813f5bb](https://github.com/fulldecent/zellij-strider-ng/commit/813f5bb09c8f14d49a6e1811c804acfa2eead4ba))
* require the stored attestation to match the local bundle ([b3808c5](https://github.com/fulldecent/zellij-strider-ng/commit/b3808c5b79d91e0ac73fddc169a1dc7abf3878b2))
* resume attestation upload from the published sidecar ([c4982d0](https://github.com/fulldecent/zellij-strider-ng/commit/c4982d02420ec596dacd93bb9315fc6282152f83))

## [1.0.0](https://github.com/fulldecent/zellij-strider-ng/compare/v0.0.0...v1.0.0) (2026-11-30)


### Features

* list files and answer the filepicker. ([f0ff903](https://github.com/fulldecent/zellij-strider-ng/commit/f0ff90331de44d4a71e0936567aa5bb0529bb5cd))


### Bug Fixes

* keep hostile names from changing the list. ([e967267](https://github.com/fulldecent/zellij-strider-ng/commit/e9672671c91cb6e52bd6ab5fa3d57b742991c476))

## Changelog

## Unreleased

- The file list follows the built-in strider plugin in Zellij 0.46.1. Typing filters the directory. `/` returns to the directory Zellij opened. Enter opens a directory, a file, or a terminal.
- A private `filepicker` pipe answers `filepicker_result` with the same arguments and the chosen path, then closes. `open_directly true` opens the path in place of this pane.
- The `strider` and `filepicker` aliases both load this plugin. `caller_cwd` wins over the alias `cwd`.
- A control character in a name is drawn as a replacement character. The opened path keeps the original characters. A backslash in a Unix name stays a backslash. An active find is rebuilt when the directory listing changes.
