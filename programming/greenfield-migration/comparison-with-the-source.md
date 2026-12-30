# Comparison with the Source

Two spec auditors compare the bundle with the source by reading. The first one does the audit of the bundle. The second one is a fresh session that never saw the result of the first one. It keeps its list in its own scratch folder until the list is complete. Then it joins the two lists in `source-comparison.md` of the workspace. That file names the source, so no role of the build side opens it.

## Both directions

Before the build starts, the first auditor compares each `kept` row of the parity map, and the part of each `changed` row that stays the same:

- From the specs to the source: each rule has an origin.
- From the source to the specs: the auditor lists each behavior of the row in the source. Beside each one stands a quote from the specs with its rule ID, or the row that names its removal. A behavior with neither gets the word "missing" and is a finding.

## Origins

The auditor opens each origin that the [parity map](./templates/parity-map.md) names, with no exception, and makes sure that it exists and supports the row. An approval of the whole map is no origin for a difference that nobody named to the operator. A row with no origin returns to the spec writer as an open question, and the auditor judges no rule against it. A row that says `kept` while its rule differs from the source is a finding, and takes [the steps for a difference](./tests-and-the-source-run.md#a-difference-on-a-kept-row).

## Dropped rows

The auditor reads each dropped row for two things. A protection inside the dropped feature that nobody named to the operator is a finding. A promise that the conversation made in place of the feature needs a rule.

A dropped protection that now belongs to the host or to another tool goes into the plan of the switch to the new program, with a test before the switch. That plan is a section of `source-comparison.md`.

## The refusal table

A row covers a whole feature, so a reader confirms the feature and does not see that a list inside it is short. The second auditor therefore lists each place in the source code that refuses, denies, stops, hides, or asks. The table for a part of the source exists before the build of that part. The same second auditor makes every table, also after the join, because the list comes from the source code. Only the sample needs a reader who never saw the first result.

The tests of the source are a good start, the code decides whether the list is complete, and the list never comes from the parity map. Each entry has the rule ID with a quote from the specs, or the row that names its removal, or the word "none", which is a finding.

The table also answers one question for each action of the program: "Which process, file, or window of the user can end or change by this action, and what does the source do against it?" Such a protection has no error text. Ask it first for each service that is new in the design, because an update or a crash of the service can end what it started.

## The sample

The second auditor also reads a sample of the other rows once, with quotes, before the first copy of the specs to the build side. If the join shows that the first list lacks one difference of the sample, the second auditor reads all rows.

## The judge of a repair

A repair can open a new problem. A session that wrote neither the finding nor the repair judges each repair.

## The verdict

The auditor gives one verdict for each file of the bundle, and names each open rule ID: a rule with a finding or a question that nobody settled. The build can go on with the closed rules, and a slice with an open rule waits. The runner gives the build side the full list of open rule IDs with each copy of the specs. In a gap in words, the behavior is decided and matches the source, and only the text of the rule is unclear or incomplete. It goes into a list in `source-comparison.md`, with the slice that is its deadline, and starts no new audit. A missing or different behavior is always a finding.

## Worked scenario

The second auditor of `notewell` writes the refusal table for the part of `jotter` that deletes notes. The tests of the source name one refusal, and a search of the code finds another:

```sh
grep -nE 'die|exit [1-9]|read -p' ../../jotter/src/delete
```

The last entry comes from the question about each action, because its code prints nothing:

```text
src/delete:12  refuses an unknown id           notes:delete-needs-a-note, "MUST refuse an unknown id"
src/delete:20  asks before a pinned note       the row `jotter pin`, dropped
src/delete:31  keeps a note open in an editor  none
```

The spec writer asks the operator about the last entry. The slice for `notewell delete` waits for the answer, and the other slices go on.
