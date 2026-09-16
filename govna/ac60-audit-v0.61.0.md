<!-- audit: emitted-by govna executable v0.26.0 with embedded canon v0.61.0 sha256:0748eb8ecf5361631077fb2fa53e626eaebafa8e4eae44030960219692f0276b -->
# AC60 Adopt Govna Governance Files v0.61.0

## Summary

This AC updates `rkit` to Govna's embedded governance files (canon v0.61.0). The result label (classification) beside each path explains why Govna can update it, must leave it unchanged, or needs a Director choice. Installing the selected updates is the adoption step.

Govna found 6 files ready to update, 0 required control files to add, 0 files needing a Director decision, and 4 files that will stay unchanged.

## In Scope

### Files ready to update

- `build.sh` — `clear-sync`: the file still matches the previously installed Govna version and is safe to update.
- `govna/build-release.md` — `clear-sync`: the file still matches the previously installed Govna version and is safe to update.
- `govna/canon-baseline.txt` — `clear-sync`: the file still matches the previously installed Govna version and is safe to update.
- `govna/code-stacks.md` — `clear-sync`: the file still matches the previously installed Govna version and is safe to update.
- `govna/development-guidelines.md` — `clear-sync`: the file still matches the previously installed Govna version and is safe to update.
- `govna/metadata.txt` — `clear-sync`: the file still matches the previously installed Govna version and is safe to update.

### Required control files

- None.

### Files needing a Director choice

- None.

### Audit Review

- Use the same resolved Govna executable that emitted this AC.
- Verify its detailed version output matches this AC's guarded marker.
- Create one unique system-temporary scratch directory outside this repository.
- Render the selected canon into that directory once with the resolved executable.
- Verify the rendered `govna/canon-baseline.txt` canon version matches this AC's guarded marker.
- Compare `build.sh` with `diff -ru <scratch>/build.sh build.sh`.
- Compare the canon zone of `govna/build-release.md` above exact boundary `## Project Practices` with `diff -u --label '<scratch>/govna/build-release.md' --label 'govna/build-release.md' <(awk -v boundary='## Project Practices' '{ line = $0; sub(/\r$/, "", line); if (line == boundary) exit; print }' '<scratch>/govna/build-release.md') <(awk -v boundary='## Project Practices' '{ line = $0; sub(/\r$/, "", line); if (line == boundary) exit; print }' 'govna/build-release.md')`.
- Compare `govna/canon-baseline.txt` with `diff -ru <scratch>/govna/canon-baseline.txt govna/canon-baseline.txt`.
- Compare `govna/code-stacks.md` with `diff -ru <scratch>/govna/code-stacks.md govna/code-stacks.md`.
- Compare the canon zone of `govna/development-guidelines.md` above exact boundary `## Project Practices` with `diff -u --label '<scratch>/govna/development-guidelines.md' --label 'govna/development-guidelines.md' <(awk -v boundary='## Project Practices' '{ line = $0; sub(/\r$/, "", line); if (line == boundary) exit; print }' '<scratch>/govna/development-guidelines.md') <(awk -v boundary='## Project Practices' '{ line = $0; sub(/\r$/, "", line); if (line == boundary) exit; print }' 'govna/development-guidelines.md')`.
- Compare `govna/metadata.txt` with `diff -ru <scratch>/govna/metadata.txt govna/metadata.txt`.
- Review the exact proposed rules.
- Check rule overlap and placement.
- Resolve every candidate reference.
- Measure prospective contract growth.
- Verify target-side acceptance evidence.
- Keep this emitted AC and every consumer file unchanged.
- Remove the exact scratch directory before reporting Audit completion or a blocker.
- Use no JSON diff field as required review evidence.

### Adoption Instructions

- Resolve every Director choice in chat.
- Leave this generated AC unchanged.
- Create a temporary copy of the embedded Govna files with `govna render`.
- Confirm each file selected for update exists in the selected CODE render.
- Apply each Director choice only to its authorized file region.
- Write `govna/canon-baseline.txt` as the final file update.

## Out Of Scope

- `CHANGELOG.md` — `preserve`: the preserve list says to keep the repository's version.
- `README.md` — `preserve`: the preserve list says to keep the repository's version.
- `arch.md` — `expected-divergence`: the repository is expected to keep its own version of this file.
- `plan.md` — `expected-divergence`: the repository is expected to keep its own version of this file.

## Migration findings

- None.

## Acceptance Tests

**AT1** [Automated] [Pre-release gate] — Verify every file selected for update except `govna/canon-baseline.txt` against the rendered Govna files and every preserved file against `govna/preserve.txt`.

**AT2** [Automated] [Pre-release gate] — Preserve the protected region in `govna/build-release.md` from `## Project Practices` through EOF with SHA-256 `9dccbd5d6ca98b15831448773513d8a95f2a088de0e07e7811282e30a2931125` for any update choice.

**AT3** [Automated] [Pre-release gate] — Preserve the protected region in `govna/development-guidelines.md` from `## Project Practices` through EOF with SHA-256 `b989a83631c6835e81281f425b4f533ae1c4ce939d0957132e7dea79b16ecbd9` for any update choice.

**AT4** [Automated] [Pre-release gate] — Run `./build.sh` after the selected file updates and before `govna/canon-baseline.txt` installation (selected from exact AGENTS.md declarations).

**AT5** [Automated] [Pre-release gate] — Verify the final file update installed `govna/canon-baseline.txt` from the same temporary render.

## Status

`PENDING` — immutable audit emission; workflow state is tracked in the active session.
