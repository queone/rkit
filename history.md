# rkit History

One section per release that made a decision or accepted a risk, newest first, with the reason for each. What a release changed is in `CHANGELOG.md` and git, and settled design is in `arch.md`. Search this file before you ask to reopen a decision.

The full text up to v1.18.4, with the blocks that some bullets here refer to, is in `git show v1.18.4:./history.md`, run from this folder.

## v1.19.0

Decisions:
- In `fr` and `bak`, a lone `-h`, `-?`, or `--help` prints help, and in `retotal` a lone `-?` does. It is
  no longer a search pattern or a path, because the `gavel` help check needs all three flags. A path such
  as `./-h` still reaches such a file. The three utilities take a MINOR bump (Director, 2026-12-17).
- Help line three is the bare repository URL for every utility, taken from `repository` in `Cargo.toml`,
  so help and the build check cannot drift.
- Help section headings keep their old color `38;5;15`; only the three header lines take new colors.

Risks:
- The `retotal` help test cannot see a read of a file named `-?` whose error is ignored. A read seam was
  out of scope; the help check runs before the only code that reads the file.
- After release, run `./build.sh` on the tagged commit to install the utilities into Cargo's bin folder,
  then check that `tree -h` prints `tree v1.4.1` and the new header.

## v1.18.4

No product changes.

## v1.18.3

Decisions:
- The older name `governa` stays for now, in `GOVERNA_FORCE_TTY`, three notes, and test data
  (Director, 2026-12-13).

Risks:
- One check runs only after the release: the release tag must hold the old names in no file other than
  `history.md` and `CHANGELOG.md`.

## v1.18.2

No product changes.
