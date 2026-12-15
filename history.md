# rkit History

One section per release, newest first: what the release added, changed, removed, or deferred in the product, its design, and its code, and why. Governance, toolchain, and release mechanics stay in `CHANGELOG.md` and git. Settled design is in `arch.md`. Search it to learn why a release changed the product.

## v1.18.4

No product changes.

## v1.18.3

Changed:
- The shared project files now come from `gavel` v0.16.0, and the guides moved from `govna/` to `gavel/`.
- `arch.md` and `plan.md` name the new folder. No utility changed.
- Two `repoctl` clone tests use the made-up owner `acme` in place of `govna`. Their checks are the same.

Decisions:
- The older name `governa` stays for now, in `GOVERNA_FORCE_TTY`, three notes, and test data
  (Director, 2026-12-13).

Risks:
- One check runs only after the release: the release tag must hold the old names in no file other than
  `history.md` and `CHANGELOG.md`.

## v1.18.2

No product changes.
