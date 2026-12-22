# Unreleased

## Added

* Add Simplicity (`.simpl`) formatting with `simfmt --simpl`. `--simf` stands for SimplicityHL, which stays the default.
* Add `pretty_simpl_please` and `FormatterSession::with_language` to `prettysimf`.
* Add `[simf]` and `[simpl]` tables to `simfmt.toml` for options of one language.
* Add logs of the formatting steps, enabled with the `SIMFMT_LOG` environment variable.

# 0.0.4 - 2026-12-08

## Added

* Add Bitcoin contract formatting fixtures and verify that formatting preserves the commitment Merkle root (CMR) with `BitcoinJetHinter`. [#20](https://github.com/BlockstreamResearch/simfmt/pull/20)
* Include the short Git commit hash and date in `simfmt --version` when available. [#19](https://github.com/BlockstreamResearch/simfmt/pull/19)

## Changed

* Bump `simfmt` from 0.0.3 to 0.0.4 and `prettysimf` from 0.0.1 to 0.0.2.
  `prettysimf` 0.0.2 carries the `simplicityhl` 0.10.0 upgrade and the parsing/formatting split behind the verbose timings below, so library users get the same behavior as `simfmt`. [#20](https://github.com/BlockstreamResearch/simfmt/pull/20), [#23](https://github.com/BlockstreamResearch/simfmt/pull/23)
* Bump `simplicityhl` from 0.9.0 to 0.10.0. [#20](https://github.com/BlockstreamResearch/simfmt/pull/20)
* Report parsing and formatting times separately in verbose mode and show which config file is used for each input. [#19](https://github.com/BlockstreamResearch/simfmt/pull/19)
* Enable Clippy's pedantic lints in CI and `just lint`. [#19](https://github.com/BlockstreamResearch/simfmt/pull/19), [#20](https://github.com/BlockstreamResearch/simfmt/pull/20)
* Centralize MIT licence metadata in the workspace and update the copyright holder to Blockstream. [#20](https://github.com/BlockstreamResearch/simfmt/pull/20)

## Fixed

* Use the `simfmt` repository URL in the publish script's crates.io User-Agent. [#21](https://github.com/BlockstreamResearch/simfmt/pull/21)

# 0.0.3 - 2026-11-27

## Added

* Add formatting and CMR coverage for a voucher contract that uses the unstable `raw_hash` builtin. [#17](https://github.com/BlockstreamResearch/simfmt/pull/17)

## Changed

* Upgrade `simplicityhl` from 0.7.1 to 0.9.0 and the `smplx-std` test dependency from 0.0.9 to 0.3.0. [#16](https://github.com/BlockstreamResearch/simfmt/pull/16), [#17](https://github.com/BlockstreamResearch/simfmt/pull/17)

## Fixed

* Correct the `simfmt` name in formatting failure messages. [#15](https://github.com/BlockstreamResearch/simfmt/pull/15)

# 0.0.2 - 2026-08-31

## Added

* Add [`cargo binstall`](https://github.com/cargo-bins/cargo-binstall) compatibility. [#12](https://github.com/BlockstreamResearch/simfmt/pull/12)

# 0.0.1 - 2026-08-24

## Added

* Initial repository implementation. [#2](https://github.com/BlockstreamResearch/simfmt/pull/2)
