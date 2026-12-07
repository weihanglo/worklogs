# Writing style

## Formatting

* Use Semantic Line Breaks, but don't be too aggressive adding link breaks
* No newline at the beginning of file
* Markdown headings should have newlines around them
* Lists: newlines before first item and after last item
* Use `*` for all list markers (not `-`)
* List item continuation lines should have 2-space indentation

## Confidentiality

* Use `$WORK` placeholder for company/employer
* No internal project names, codenames, customer or partner details
* Keep metrics and technical details generic

## Narrative Style

* Lead with outcomes: "Unblocked stabilization" not "Advanced system"
* Use outcome-focused verbs: Stabilized, Enabled, Fixed, Unblocked
* Avoid process verbs as opening: Reviewed, Approved, Discussed, Worked on
  (the weekly guide lists exceptions)
* One purpose per bullet; split or drop items stitched together with "and"
* Explain WHO benefits, WHAT it enables, WHY it matters
* Connect to bigger initiatives: Rust Project Goals, RFCs, ecosystem needs
* Include context links: issues, RFCs, design docs, Project Goal pages
* Avoid confusing reader when you're not the implementor/author (clarify role if needed)
* Combine discovered work with its source (e.g., optimizations found during feature work)
* Be specific about scope: "one step toward stabilization", "beta backport"

## Workflow Guides

For specific summary generation workflows, see:

* `.guides/weekly-summary.md` - Generating weekly summaries from daily logs
* `.guides/monthly-summary.md` - Generating monthly summaries from weekly entries
