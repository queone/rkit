# rkit Plan

## Product Direction

Describe the product direction.

## Ideas To Explore

Ideas captured for future reference. A bullet list — each line starts with `- IE<N>: ` (sequential N) for stable references. Two kinds: (a) **pre-rubric IE** — `IE<N>: <one-liner>`, awaiting director discussion and the objective-fit rubric (see `AGENTS.md` Approval Boundaries); (b) **AC-pointer** — `IE<N>: <one-liner> → govna/ac<N>-<slug>.md`, pointing at a drafted AC stub not yet through critique. A pre-rubric entry that clears the rubric converts to an AC-pointer at AC-draft time, keeping its `IE<N>` number. Remove entries when the idea is rejected, retired, or (for AC-pointers) the AC has shipped and its file deleted. Not a historical record.

- IE1: Migrate every utility's help and version output to the canon `## CLI Usage Formatting` rules in `govna/development-guidelines.md` (one shared renderer; `-h`, `-?`, `--help` and `-v`, `--version` in every utility; name, description, and URL header lines; README `### Usage` byte-equal to plain help). Ten utilities lack `-?` today and none share a renderer.
