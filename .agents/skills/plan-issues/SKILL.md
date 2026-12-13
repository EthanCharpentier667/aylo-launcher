---
name: plan-issues
description: Turn a plan or a feature into GitHub issues for the AYLO Launcher - an epic with sub-issues, real blocked-by dependencies, labels and the milestone - with the gh CLI. Use when asked to "create the issues", "file the tasks", "create an epic", "break this down into issues", "link issues", "set blocked by", or to file a single issue or bug.
---

# Plan and file issues

Uses `gh` only. `$R` is `repos/$(gh repo view --json nameWithOwner --jq .nameWithOwner)`. Issues live in this
repository. Labels hold the area and the kind; there are no priority or size labels: write the priority and the size
in the body (`Priority: P1 · Size: M`).

## 0. Duplicates

```sh
gh issue list --state all --search "<keywords>" --limit 30
gh issue list --label epic --state open
```

If an issue already covers it, update that one instead.

## 1. The plan first

For several tasks, write or update the plan in `docs/plan.md` before filing: a task id per task (`LCH-NN`), what it
blocks, its priority and size. The issues are made from the plan, never the other way round.

## 2. The epic, then the children in dependency order

Titles: `[Area] LCH-NN: <summary>` for a task of the plan, `[Area] <summary>` otherwise. Area is one of Shell, UI,
Catalog, Install, Projects, Launch, Settings, Updater, CI, Release, Docs or Infra. The epic carries the `epic` label
and a checklist of its tasks. Create the children in topological order (a blocker before what it blocks).

Bodies follow `.github/ISSUE_TEMPLATE/task.md`: Summary, Context, Tasks, Acceptance criteria, Technical notes,
References, with the task id and `Priority · Size` first. Put each body in a file:

```sh
gh issue create --title "[Install] LCH-07: Engine installer" --body-file body.md \
  --label backend --label enhancement --milestone "v1.0"
```

## 3. Links

The REST API takes the issue's **database id**, not its number:

```sh
gh api $R/issues/<n> --jq .id
gh api $R/issues/<epic>/sub_issues -X POST -F sub_issue_id=<child database id>
gh api $R/issues/<n>/dependencies/blocked_by -X POST -F issue_id=<blocker database id>
```

A "Blocked by #x" written in the body links nothing: always make the relationship as well.

## 4. Read everything back

```sh
gh api $R/issues/<epic>/sub_issues --jq '[.[].number]'
gh api $R/issues/<n>/dependencies/blocked_by --jq '[.[].number]'
```

Compare them with the plan, fix the differences, and list the issue numbers in your report.

## A bug

One issue with its area label and `bug`: the steps, what happens, what was expected, the OS and the launcher version.
