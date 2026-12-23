# Changelog

## [1.1.2](https://github.com/fulldecent/zellij-strider-ng/compare/v1.1.1...v1.1.2) (2026-12-23)


### Bug Fixes

* classify skipped commits by subject and ignore superseded pending releases ([dcb4bfa](https://github.com/fulldecent/zellij-strider-ng/commit/dcb4bfa3e306c4f23abf88ca971aea06e5832e7b))
* keep a labeled button continuous after an unnamed key ([9d055a6](https://github.com/fulldecent/zellij-strider-ng/commit/9d055a6d1388a5bb2329e7286e9c28f703130b8c))
* keep two spaces after an unnamed key ([f7eef98](https://github.com/fulldecent/zellij-strider-ng/commit/f7eef9824b016f86b1a2fb97bf9833b32c23ae04))
* match mixed-case feat, fix, and perf subjects ([53fc46d](https://github.com/fulldecent/zellij-strider-ng/commit/53fc46d4db4d2ddc4533c455d597b174c60c6d08))
* refresh the skipped-release baseline and keep tags on main ([1af0e7c](https://github.com/fulldecent/zellij-strider-ng/commit/1af0e7c2092cd31d16100346d38c515d080fc219))
* reverse only unlabeled keys and keep two margin spaces ([f8be0ec](https://github.com/fulldecent/zellij-strider-ng/commit/f8be0ec3e7b4d31d73b7e7f717bee89c57d6a5a1))
* skip the release scan when HEAD is already published ([a093e2a](https://github.com/fulldecent/zellij-strider-ng/commit/a093e2a538f27565bfd6391d447c60e5a414f251))
* treat a draft release as still unpublished ([6cfaabb](https://github.com/fulldecent/zellij-strider-ng/commit/6cfaabbfa886ff3d8dec3ff0de587609a09b62b8))
* use a published release or the bootstrap tag as the scan baseline ([7ab86c1](https://github.com/fulldecent/zellij-strider-ng/commit/7ab86c1189292a7fe86d533492ebd1d86f80ec04))
* use an unreleased version tag as the bootstrap scan baseline ([5cf1645](https://github.com/fulldecent/zellij-strider-ng/commit/5cf1645c5b8d5acb43f33d5be6e1eb6dfdad0dea))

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
