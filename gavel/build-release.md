# Build and Release

## Build and Test Rules

- Keep one build command, `./build.sh`, and route formatting, checks, tests, and packaging through it.
- Expect `./build.sh` to run the `gavel` release that its `_build_pin` line names. The first build on a new
  pin installs that release with `go install`, so it needs a usable Go toolchain.
- Expect a build to install utilities into Cargo's bin folder only from a clean commit with a `vX.Y.Z` tag
  at `HEAD`. Any other build installs them into a private folder for the repository and prints its path.
- Keep release work out of routine implementation.
- Require formatting, static checks, automated tests, and behavior-aligned docs to pass.
- Run `./build.sh --markdown` (`-m`) when only Markdown files changed since the last commit. It runs only the
  Markdown checks, or the full build when another file changed, and never counts as release evidence.
- Put the project's own automated checks in an executable `gavel/check.sh`. A full build runs
  `gavel/check.sh before TIER` ahead of its first step and `gavel/check.sh after TIER` after its last;
  a Markdown-only `./build.sh --markdown` runs only the second. TIER is `markdown` in that run, the
  word after `-c` or `--check=`, or else `default`. The script chooses what each TIER runs.
- Only the `after` call of a full build that built a utility has `$GAVEL_CHECK_BIN`, a folder
  with this build's utilities, and in that call `PATH` starts with that folder. Run each check of a
  utility in that call only: in every other, `PATH` is the caller's. Exit nonzero for a TIER the
  script does not know, and when a check chosen for the call fails or cannot run.
- Keep the script a thin launcher. Put its logic in Go tests in a module under `gavel/check/`, run
  them from that folder, and call `t.Parallel()` in each test that shares no state with another.
  Keep each check in the stack's own tests when those tests can cover it.

## Pre-Release Checklist

1. **Run prep.**
   - Write a release message of at most 80 bytes, on one line, that names the user-visible result and each
     AC in the batch, and no other AC.
   - Name each direct change inside that result, without an AC reference.
   - Meet the version-target rule in `## Project Practices`, if any.
   - Run `./build.sh prep vX.Y.Z "message"`; add `--dry-run` (`-n`) to look without writes, or `-v`
     (`--verbose`) to stream Cargo's output.
   - Expect prep and release to write Git objects for their snapshots; a declined release leaves objects
     for Git to prune.
   - Prep runs no build, so run the full build first. Before its writes, prep checks `Cargo.toml`. It
     sets the package version and a lone binary's version, and refreshes `Cargo.lock` with
     `cargo check`.
   - A failure after writes prints restore commands for the planned files and any lockfile; a failure
     to print the report does not. Restoring those files overwrites later edits.
2. **Run the printed release command.**
   - The command includes `--tree` with the snapshot prepared by prep. Release rejects a changed tree.
   - Without `--yes`, check the candidate files and steps it shows, then approve its prompt to commit,
     tag and push. Release does not rebuild or reinstall. If the new commit fails verification,
     the script prints a command to undo that commit and keep the files.
   - Append `--yes` (`-y`) only under `AGENTS.md` `## Release`, after its changed-path list.
   - After release, run `./build.sh` on the tagged commit to install the utilities into Cargo's bin folder.

## CHANGELOG Conventions

- Prep writes each `CHANGELOG.md` row; leave old rows as they are and add no backfill.

## Release History Format

- Start a new `history.md` with the heading `# <repository name> History` and the paragraph below.
- Head each release section `## vMAJOR.MINOR.PATCH`, newest first, from the first release after adoption.
- Write no section for a release with no decision and no accepted risk.
- Use only the labels `Decisions:` and `Risks:`, in that order; skip an empty label.
- Write each label on its own line, then one decision or accepted risk per bullet, with its reason, in
  condensed Simplified Technical English.
- Use at most 30 words in a bullet and 150 in a section; prep refuses a section over either limit.
- Do not sign or date bullets.
- Indent each later line of a bullet by two spaces.
- When a release replaces an earlier decision, add `(replaced in vX.Y.Z)`, with the new release's version,
  to the end of the old bullet.

> One section per release that made a decision or accepted a risk, newest first, with the reason for each. What a release changed is in `CHANGELOG.md` and git, and settled design is in `arch.md`. Search this file before you ask to reopen a decision.

## Project Practices
