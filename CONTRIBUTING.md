# Contributing

Thank you for helping. Bug reports, ideas, translations and code are all welcome.

## Before you start

- **Bugs and ideas:** open an issue with the form for it. For a security problem, see
  [SECURITY.md](SECURITY.md) instead.
- **Code:** for anything bigger than a small fix, say in an issue what you plan first, so nobody
  builds something that does not fit.
- **One reader:** Mangarove is made for one person and Suwayomi's one library. Ideas for several
  people with their own libraries are out of scope.
- **Translations:** [Translating](docs/translating.md) explains how, without knowing Rust.

## Making a change

[Development](docs/development.md) explains building, the stand-in for Suwayomi, the tests and how
the code is laid out. In short:

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
bash tests/run.sh            # the browser tests, in Chromium and Firefox; needs Docker
```

The CI runs the first three and builds the image on every pull request.

- **Style:** `rustfmt.toml` and `clippy.toml` hold the settings; `.editorconfig` covers the rest.
  No `unwrap` or `expect` outside tests: handle the error, or show why it cannot fail.
- **Texts:** every text a reader sees is in `locales/en` and used through `tr!` in Rust or `tx` in
  scripts. A unit test fails on text written into the code.
- **Pages:** finished HTML from the server, with small scripts on top. A page works before its
  script runs where it can, keeps to the Content-Security-Policy (no inline styles or scripts) and
  is usable by keyboard and screen reader.
- **Tests:** a browser test for anything a reader can see or do, against
  `tests/mock_suwayomi.py`, never a real library.
- **Docs:** update the docs and `CHANGELOG.md` when a reader would notice the change.

## Pull requests

Keep one change to one pull request, say what changes for the reader and why, and link the issue
with `Closes #N`. Contributions are under the project's [GPL-3.0](LICENSE) license.

Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md).
