# Rule packs

A rule pack is data only: a gzip tar (`.codexpack`) of JSON records, a manifest, a sheet layout and
images, with a `SHA256SUMS` list. The app reads it; it never runs anything in it.

## The checker

One program checks a pack the same way the app does: `codex-pack-check`. Install it from a tagged
commit of this repo:

```bash
cargo install --locked --git https://github.com/electricm0nk/codex.git --tag <release tag> codex-pack
```

or, from a checkout of this repo, `cargo install --locked --path crates/codex-pack`.

Run it on a built pack or on a pack's source folder:

```bash
codex-pack-check my-pack-0.1.0.codexpack
codex-pack-check src/
```

A source folder is built first the way a pack's build does: every file beneath it by its path, a
fresh `SHA256SUMS`, a repeatable gzip tar. The checker prints one line per error,
`<member>:<record>:<field>: <what is wrong>. Fix: <how>`, every error and not only the first, then
`<path>: <N> errors` on stderr. It exits 0 when the pack has no error, 1 when it has any, and 2 when
the path cannot be read.

`codex-pack-check docs/packs/example` checks the invented example pack and prints `0 errors`.
