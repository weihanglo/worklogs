# Yearly Summary Guide

Agent-oriented rules for generating yearly (H1/H2) summaries in `yearly.md` from monthly entries in `monthly.md`.

## Overview

Yearly summaries differ from monthly summaries in abstraction level and narrative style.
They tell a cohesive story of the half-year rather than just aggregating monthly entries.

**Key differences from monthly:**

| Aspect | Monthly | Yearly |
|--------|---------|--------|
| Abstraction | PR/feature level | Strategic theme level |
| Narrative | Bullet items | Story with overview |
| Detail | Individual PRs | Aggregated outcomes |
| Audience | Self-reference | Manager, external readers |

## Workflow

### 0. Generate Statistics

Run the statistics command to get metrics for the summary header:

```bash
# H1 stats (Jan-Jun)
cargo run --bin worklog-stats -- worklogs/daily.md --from 2025-01 --to 2025-06

# H2 stats (Jul-Dec)
cargo run --bin worklog-stats -- worklogs/daily.md --from 2025-07 --to 2025-12
```

Output looks like:

```markdown
## 2025 H1

* 141 days logged
* 96 PRs authored
* 176 PRs reviewed
* 172 issues triaged
* 6 FCPs, 2 RFCs reviewed
* Contributed to 8 repositories
```

Place this block at the top of each H1/H2 section in `yearly.md`, before the narrative overview.

**Metrics explained:**

* **Days logged** — unique dates with entries in daily.md
* **PRs authored** — unique URLs under "PR submissions"
* **PRs reviewed** — unique URLs under "PR reviews"
* **Issues triaged** — unique URLs under "Issue triages"
* **FCPs/RFCs** — unique URLs under those categories
* **Repositories** — unique repos you contributed code to

**Where the numbers come from:**

The block is derived from `daily.md` alone,
so it is reproducible from this repository and comparable across every half-year since 2025.
It counts what was logged:
a PR that never made it into the daily log is not counted,
and "PRs authored" includes PRs closed without merging.
Treat it as an activity measure, not an outcome measure.

GitHub search is the definitive source for outcomes.
Cross-check the block with the same date range:

```bash
Q() { gh api -X GET search/issues -f per_page=1 -f q="$1" --jq .total_count; }
R=2026-01-01..2026-06-30
Q "is:pr author:@me created:$R"                        # PRs opened
Q "is:pr author:@me is:merged merged:$R"               # PRs merged
Q "is:pr reviewed-by:@me -author:@me closed:$R"        # PRs reviewed (proxy, see below)
Q "is:issue commenter:@me updated:$R"                  # issues commented on (proxy)
# repositories with at least one merged PR
gh api -X GET search/issues --paginate -f per_page=100 \
  -f q="is:pr author:@me is:merged merged:$R" \
  --jq '.items[].repository_url' | sort -u | wc -l
```

Caveats of the GitHub numbers:

* Search cannot filter by review date; `closed:` (or `updated:`) is a proxy for when a review happened
* "Issues triaged" has no GitHub equivalent; `commenter:` counts every issue commented on
* FCPs and RFCs have no reliable query; keep the worklog counts for those
* Search returns at most 1000 results per query; split the range if a count approaches that

The two sources will not agree, and that is expected.
A growing gap means the daily log is missing entries, not that the script is wrong.
When the GitHub numbers are quoted in a summary, say which source they came from.

**Partial periods:**

When a half-year is summarized before it ends,
add an italic note under the stats block stating the as-of date
(for example `*Partial: covers 2026-07-01 through 2026-12-02. Rerun the statistics ... once the year closes.*`),
and rerun the script once the period closes.

### 1. Extract

* Read all monthly entries for target half-year (H1: Jan-Jun, H2: Jul-Dec)
* Identify major initiatives spanning multiple months
* Note Rust Project Goals ownership/championship
* Track stabilizations, RFC work, cross-team efforts
* Note threads that span both halves (implemented in H1, stabilized in H2)
* Verify goal roles against the goal documents, not memory:
  the champion table at the top of each goal file in rust-lang/rust-project-goals
  (2026 goals live in one `src/2026/` directory, with no h1/h2 split).
  Claim champion only from the month the goal was accepted.
  If the rendered goal page 404s, link the tracking issue on rust-lang/goals instead.

```bash
curl -fsSL https://raw.githubusercontent.com/rust-lang/rust-project-goals/main/src/2026/<goal>.md \
  | rg -i 'status|champion|point of contact|tracking issue'
```

### 2. Categorize by Strategic Theme

Don't copy monthly categories. Choose categories that reflect actual work patterns.

**Example categories (adapt as needed):**

* Rust Project Goals — official goals where user is owner/champion
* Stabilization — features driven toward stable
* Performance & Build Speed — measurable improvements
* Bug Fixes & Regression Triage — maintainer reliability work
* User Experience & Linting — user-facing improvements
* Supply Chain & Security — provenance, auditing, publishing
* Cross-team & Infrastructure — work affecting multiple teams/repos
* Community Leadership — mentoring, contributor guidance

**One home per storyline:**

Pick the section by the story, not by the kind of activity.
The `dev` profile thread (a team decision, a config FCP, a debuginfo change)
is one bullet in one section,
even though it contains a decision, a stabilization, and a performance win.
The first 2026 H2 draft split such threads across Goals, Stabilization, and Faster Builds,
and the reader had to reassemble them.
The Rust Project Goals section states the role and links the goal;
the work itself lives in exactly one theme section.
Mention mentoring once, under Community Leadership;
in theme bullets write "landed a colleague's X" rather than retelling the mentoring.
Headers are plain, parallel noun phrases without taglines
("Supply Chain & Security", not "Stabilization: pushing features across the finish line").

### 3. Write Strategic Overview

Start with 5-8 line overview summarizing the half-year:

* What were the 2-3 major focuses?
* Key outcomes with numbers if available (e.g., "10x speedup")
* Who was unblocked (name companies/projects)
* Other highlights (mentoring, cross-team work)

### 4. Write Section Content

**Accuracy of role:**

* "Prototyped as goal owner" — you designed and implemented
* "Served as goal champion" — you provided feedback, not primary implementer
* "Drove" — you pushed the process forward
* "Shepherded" — you guided through FCP/stabilization process
* "Reviewed" — you provided feedback on others' work
* "Attempted" / "Drafted" — work not yet landed

**Clarify who wants what:**

* "$WORK wants X" — internal business need
* "Requested by [Company/Project]" — external demand
* "Unblocks [specific users]" — name beneficiaries

**Connect related work:**

* Show how pieces fit together (e.g., "checksum freshness complements new build directory layout")
* Reference Rust Project Goals when applicable

**Size budget:**

Aim for the size of the previous half, roughly 1,000 to 1,300 words:
six to eight sections, two to five bullets each, three to eight lines per bullet.
The first 2026 H2 draft was twice that and read as a condensed monthly.

```bash
awk '/^## 2026 H2/{f=1} /^## 2026 H1/{f=0} f' worklogs/yearly.md | wc -w
```

**Detail test:**

Keep a flag or option name only when it is the feature's name a user would type or search for
(`profile.trim-paths`, `min-publish-age`).
Drop names of internal mechanisms, per-regression flag names, and lists of version numbers;
"steered two nightly regressions to reverts" is the yearly level, the flags are in `monthly.md`.
Keep a number only when it sells the outcome (percent saved, lines removed, years waited).

**Cross-half continuity:**

When a thread spans halves, close it in the earlier half ("it went stable in H2")
and open it in the later half with where it started ("from my own implementation in May").

### 5. Review and Adjust

**Ask user about:**

* Items to emphasize or de-emphasize
* Role accuracy (reviewer vs implementer)
* Missing context for proposals/drafts
* Company/project names that want features

**Don't over-simplify:**

* User may want to keep detail for emphasis
* Ask before condensing bullet lists into prose
* Preserve specific beneficiary names

**After a tightening pass:**

* Keep the tightening as its own commit so the user can see what changed
* Diff before and after and list every cut;
  restore anything that names a beneficiary or shows coordination
* Re-check attribution whenever two bullets from different repositories are merged
  (a Cargo-side Git 3.0 fix drifted into the git2-rs bullet this way)

## What to Include

* Rust Project Goal ownership and championship
* Major stabilizations with user impact
* Performance improvements with numbers
* Cross-team collaboration and infrastructure work
* Mentoring (can be condensed to one bullet)
* Proposals and drafts (mark as such)

## What to Exclude

* Minor refactoring, test infrastructure
* Items already covered under broader themes
* Excessive PR-level detail (belongs in monthly)

## Formatting

**Non-exhaustive lists:**

When listing items that aren't exhaustive, use "including" or similar words
to signal there's more not mentioned:

```markdown
* Shepherded multiple FCP/stabilization processes, including:
  * `pubtime` field in registry index — unblocks dependency freshness
  * TOML 1.1 parse support — newline literals without breaking MSRV

* Platform compatibility fixes, including:
  migrated Cargo to libstd flock, released `jobserver@0.1.34`,
  and fixed `cargo package` timestamp issues.

* Mentored contributors on various improvements,
  including Git submodule caching, file locking, and `-Zbindeps` bug fix.
```

This avoids implying the list is complete when items were omitted for brevity.

**Sub-lists for related items:**

Use sub-lists when items share the same type of contribution (e.g., all FCPs).

**Combining regression triage:**

```markdown
* Triaged multiple beta regressions and coordinated backports,
  including curl-sys SSL errors on FreeBSD, flaky Windows CI tests,
  and concurrent `cargo check` locking bugs.
```

Don't need full sub-list for every regression unless individually significant.

## File Layout and Commits

* Newest half first: `## 2026 H2` above `## 2026 H1`, inserted above the previous year
* Within a half: stats block, the partial note if any, the overview, then the sections
* One commit per half named `log: yearly 2026 H1`; a tightening pass is a separate commit

## Context Fetching

For GitHub links, use `gh` CLI to understand context:

```bash
gh pr view <URL> --json title,body
gh issue view <URL> --json title,body
gh pr view <URL> --comments  # if discussion matters
```

This helps:

* Understand connections between work items
* Verify role (implementer vs reviewer)
* Find who requested/benefits from features

## Examples

### ✅ Good: Strategic Overview

```markdown
H2 centered on two official Rust Project Goals
(Build Analysis, Build Directory Layout)
and driving long-awaited stabilizations that unblock enterprise users.
Key outcomes include 10x rustdoc speedup,
`-Zconfig-include` stabilization for TockOS and embedded developers,
and laying groundwork for safer multi-crate publishing.
Also mentored multiple first-time contributors
and led cross-team infrastructure discussions.
```

Why good: Names specific goals, quantifies outcomes, names beneficiaries, shows breadth.

### ✅ Good: Role Clarity

```markdown
* Prototyped [Cargo Build Analysis](...) as goal owner and implementer.
```

```markdown
* Served as goal champion for [Cargo Build Directory Layout](...),
  providing feedback on design decisions.
```

Why good: Clear distinction between owner/implementer vs champion/reviewer.

### ✅ Good: Connecting Work

```markdown
* Unblocked `-Zchecksum-hash-algorithm` by fixing rustc span tracking.
  Checksum-based freshness complements the new build directory layout,
  avoiding spurious rebuilds when mtime changes but content stays the same.
```

Why good: Shows how separate items work together.

### ❌ Bad: Monthly Copy-Paste

```markdown
## 2025 H2

### July
* Did X
* Did Y

### August
* Did Z
```

Why bad: Just reorganized monthly, no strategic narrative.

### ❌ Bad: Overstating Role

```markdown
* Championed and drove implementation of build directory layout...
```

Why bad: If you only reviewed, don't claim implementation credit.

## Quick Reference

**Before writing:**

1. Read all 6 months of monthly entries
2. Identify 2-3 major themes/focuses
3. Verify goal roles in the goal documents
4. Note what landed vs what's still draft/proposed
5. Note threads that span both halves

**During writing:**

1. Start with strategic overview
2. Group by storyline, not time; one home per thread
3. Clarify role for each item
4. Name beneficiaries explicitly
5. Connect related work
6. Stay within the size budget and apply the detail test

**After draft:**

1. Ask user about emphasis/de-emphasis
2. Verify role accuracy
3. Check draft/proposal status
4. Don't over-condense without permission
5. After tightening, diff the cuts and re-check attribution of merged bullets
