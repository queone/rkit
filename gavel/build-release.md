# Build and Release

## Build and Test Rules

- Keep one build command, `./build.sh`, and route formatting, checks, tests, and packaging through it.
- Keep release work out of routine implementation.
- Require formatting, static checks, automated tests, and behavior-aligned docs to pass.
- Run `./build.sh --markdown` (`-m`) when only Markdown files changed since the last commit. It runs only the
  Markdown checks, refuses any other changed file, and never counts as release evidence.
- Run `./build.sh fit "release message"` to check a release message; it writes nothing.

## Pre-Release Checklist

1. **Run prep.**
   - Write a release message of at most 80 bytes, on one line, that names the user-visible result and each
     AC in the batch, and no other AC.
   - Name each direct change inside that result, without an AC reference.
   - Meet this repository's version-target rule in `## Project Practices`.
   - Run `./build.sh prep -t '<token>' vX.Y.Z "message"`, with the token that the last passing full build
     printed; add `--dry-run` (`-n`) to look without writes, or `-v` (`--verbose`) to stream its output.
   - Omit the token to make prep run a full build first; `GAVEL_PREP_VALIDATION_TOKEN` stands in for `-t`.
   - Expect prep and release to write Git objects for their snapshots; a declined release leaves objects
     for Git to prune.
   - A full build runs after prep edits. It installs the package's utilities. A library-only
     package has nothing to install. Prep sets the package version and leaves utility versions alone.
   - A failure after writes prints recovery commands for the planned files and any lockfile.
     Restoring those files overwrites later edits. It does not undo a utility installation.
2. **Run the printed release command.**
   - The command includes `--tree` with the snapshot prepared by prep. Release rejects a changed tree.
   - Without `--yes`, check the candidate files and steps it shows, then approve its prompt to commit,
     tag and push. Release does not rebuild or reinstall. If the new commit fails verification,
     the script prints a command to undo that commit and keep the files.
   - Append `--yes` (`-y`) only under `AGENTS.md` `## Release`, after its changed-path list.

## CHANGELOG Conventions

- Prep writes each `CHANGELOG.md` row; leave old rows as they are and add no backfill.

## Release History Format

- Start a new `history.md` with the heading `# <repository name> History` and the paragraph below.
- Head each release section `## vMAJOR.MINOR.PATCH`, newest first, from the first release after adoption.
- Order the labels `Added:`, `Changed:`, `Removed:`, `Deferred:`, `Decisions:`, `Risks:`; skip an empty label.
- Write each label on its own line, then one fact per bullet, in condensed Simplified Technical English.
- Indent each later line of a bullet by two spaces.

> One section per release, newest first: what the release added, changed, removed, or deferred in the product, its design, and its code, and why. Governance, toolchain, and release mechanics stay in `CHANGELOG.md` and git. Settled design is in `arch.md`. Search it to learn why a release changed the product.

## Project Practices
