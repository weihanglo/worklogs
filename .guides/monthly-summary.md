# Monthly Summary Guide

Agent-oriented rules for generating monthly summaries in `monthly.md` from weekly entries in `weekly.md`.

## Month Boundaries

A week belongs to the month of its `weekly.md` header date,
the Monday after the covered week.
Work merged on April 28 sits under the `2026-05-04` header and therefore in `## 2026-05`.
When a story spans the boundary, each month says only what its weeks say
(April: "created the FCP"; May: "completed the FCP and merged").

## Audience

The monthly is the record a team lead keeps for yearly and performance reviews,
not a changelog.
Each bullet answers: what did I drive, decide, coordinate, or mentor,
who benefited, and why it matters to the Rust project or `$WORK`.
Implementation detail belongs in the weekly and in the links.

## Workflow

### 1. Extract

* Read all weekly entries from target month in `weekly.md`
* Identify related work across multiple weeks
* Look for progression patterns (Started → Continued → Completed)

### 2. Group by Theme

* Combine related PRs/discussions under broader goals
* One clear theme per bullet point
* Split unrelated work even if from same week
* Same theme across repositories is one bullet
  (Cargo's git backend and git2-rs form one "git stack" bullet)
* Several FCPs in one month can form one "drove N decisions" bullet when each alone would be thin
* Single small items either fold into one closing "smaller improvements" bullet,
  with the right verb for each, or stay in the weekly

**Valid themes:**

* Feature area: git handling, config system, build optimizations
* Major initiative: MSRV resolver, SQLite cache, gitoxide migration
* Ecosystem support: External project enablement, RFC implementation
* Stabilization work: Feature progression toward stable
* Contributor mentoring: Group mentorship across multiple PRs
* Rust Project Goals: Link to official goal pages when relevant
* Team and project governance: policies, working groups, team growth, public communication

### 3. Check Roles

Check the author of every PR before describing it
(`gh api repos/<owner>/<repo>/pulls/<n> --jq .user.login`).

* Own PR: Implemented, Fixed, Shipped, Contributed upstream
* Someone else's PR: Reviewed and landed, Merged, Signed off on, Mentored ... through
* Decisions: Drove the FCP, Led the team to, Sequenced, Held to its gate, Organized the review
* Name collaborators and teams: security response group, release team, compiler team folks, goal owners
* Claim a project-goal champion role only from the month the goal is accepted,
  and only when the goal document lists you
* "Approved" alone is a button press; say what the sign-off decided, or drop it

### 4. Write

Follow narrative style from `AGENTS.md`.
Aim for 6–11 bullets per month.

Bullet shape:

1. Role verb + outcome (1–2 lines)
2. Who benefits / what it enables (1–2 lines)
3. One forward-looking line: what it unblocks, or the `$WORK` need it meets
4. Links, comma-separated, last one ending with a period

* Keep a number only when it sells the outcome (percent smaller `target/`, GiB retained);
  drop flag values, env vars, and file names
* Name the external tools that benefit (nextest, cargo-semver-checks, rust-analyzer, sccache, uv)
* Public communication counts: release-note and announcement sections for a headline feature are a milestone bullet
* In-progress work with no shipped outcome stays only when something durable exists
  (reproducer, tracking issue, design decision), and leads with that
* Use Semantic Line Breaks: one clause per line

**Before writing:**

* Read 1-2 recent months to match tone, bullet structure, and detail level
* Note recurring patterns (mentoring, bug fixes) that may group well

## Examples

### ✅ Good: Multi-Week Initiative Grouped

```markdown
* Advanced SQLite-based index cache implementation to improve registry operation performance.
  Abstracted filesystem operations from on-disk cache, implemented core SQLite backend, and conducted performance benchmarks.
  This enables future parallel registry queries and reduces disk I/O for repeated operations —
  [rust-lang/cargo#13515](https://github.com/rust-lang/cargo/pull/13515)
  [rust-lang/cargo#13584](https://github.com/rust-lang/cargo/pull/13584)
  [rust-lang/cargo#6908](https://github.com/rust-lang/cargo/issues/6908)
```

Why good: Groups 3 weeks, leads with outcome, explains benefit, links original issue.

### ✅ Good: Role First

```markdown
* Drove four team decisions to their FCPs as the Cargo team's shepherd.
  Completed the cross-team FCPs for two RFCs: ...
  Proposed two more for stabilization: ... —
  [links]
```

Why good: the lead role is the outcome; the features are context.

### ❌ Overclaimed → ✅ Attributed

```markdown
* Split the `build-dir` lock from the `artifact-dir` lock, ...
```

The PR was another contributor's.

```markdown
* Landed the split of the `build-dir` lock from the `artifact-dir` lock, ...
```

### ❌ Bad: Chronological List

```markdown
* Week 1: Started SQLite cache work
* Week 2: Continued SQLite implementation
* Week 3: Added benchmarks for cache
```

Why bad: Lists chronologically, no user impact, process-focused.

## Quick Reference

**What to include:**

* Major features and initiatives
* FCPs driven, reviews organized, decisions led, contributors mentored
* External project impact (name projects explicitly)
* RFC/FCP participation with ecosystem impact
* Security fixes and performance improvements
* `$WORK` relevance when the need or impact is real, kept generic

**What to exclude:**

* Minor cleanups, refactoring, test infrastructure
* Version bumps unless security critical
* Items that don't fit broader theme
* Bug fixes unless significant enough to stand on their own
* Items you only merged, unless the review or sequencing was the work

**When uncertain:**

* Ask user month by month; drops are their call
* Look at previous months for consistency
* Better to omit minor items than dilute key achievements

**Linking:**

* Every link must appear in `weekly.md` under that month's weeks; add it to the weekly first otherwise
* Link Rust Project Goal pages when work relates to official goals
* Include design docs, Zulip discussions for context on major decisions

## Verification

Before committing a month:

* No bullet claims authorship of someone else's PR
* Every bullet has a role verb, a who-benefits line, and a why-line
* No unrelated items stitched with "and"
* Links trace back to `weekly.md`
* `$WORK` placeholder; no internal names or metrics
* Semantic Line Breaks; last link ends with a period
