# CDLI ATF Corpus Parser

A zero-dependency Rust parser for raw [Cuneiform Digital Library Initiative](https://cdli.earth/) ASCII Transliteration Format (ATF) dumps.

It produces:

- `sumerian_mono.txt`: cleaned Sumerian transliterations for BPE tokenization or language-model training.
- `sumerian_en_parallel.tsv`: tab-separated Sumerian–English pairs derived from `#tr.en:` lines.

## Build

Rust 1.70 or newer is required. No third-party crates are used.

```sh
cargo build --release
```

## Run

Download `cdliatf_unblocked.atf` from the [CDLI data repository](https://github.com/cdli-gh/data), then run:

```sh
./target/release/atf_parser cdliatf_unblocked.atf sumerian_mono.txt sumerian_en_parallel.tsv
```

All arguments are optional and default to the paths shown above. Through Cargo, use:

```sh
cargo run --release -- cdliatf_unblocked.atf sumerian_mono.txt sumerian_en_parallel.tsv
```

Run `atf_parser --help` for usage information.

## Parsing behavior

- Recognizes numbered transliteration lines such as `1. ...` and `12'. ...`.
- Skips empty lines, tablet headers, structural markers, and ATF metadata.
- Removes `[ ] # ! ? < >` editorial marks and normalizes whitespace.
- Writes every cleaned transliteration to the monolingual output.
- Pairs an English translation with the most recent transliteration in the current tablet.
- Clears pending translations at tablet boundaries.

The parser is intentionally small and stream-oriented. It does not attempt full ATF validation or linguistic normalization; verify vocabulary and lemmas against [ePSD2](https://oracc.museum.upenn.edu/epsd2) when required.

## Test

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Related corpora and references

- [CDLI bulk ATF data](https://github.com/cdli-gh/data)
- [CDLI Sumerian Translation Pipeline](https://github.com/cdli-gh/Sumerian-Translation-Pipeline)
- [CDLI economic texts from Sumer, YOS 18](https://cdli.earth/publications/49376)
- [ePSD project](https://www.penn.museum/research/project.php?pid=17) and [ePSD2 JSON corpus](https://oracc.museum.upenn.edu/epsd2/json)
- [SumTablets on Hugging Face](https://huggingface.co/datasets/colesimmons/SumTablets)

The input corpus and generated output files are not included in this repository.
