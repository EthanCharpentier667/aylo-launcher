---
name: open-pr
description: Open a draft pull request for the AYLO Launcher repository with the template, labels and assignee set, after verifying the change. Use when asked to "open a PR", "create a pull request", "submit", "push this for review", or when a branch is ready for review.
---

# Open a pull request

Always a draft (`--draft`). Never merge it, never push to `main`. Run the `verify` skill first and put its result in
the description.

## Rules

- **One pull request per issue.** Work that depends on another open pull request is based on its branch
  (`--base <branch>`), and its description says so.
- **Title** in the commit norm: `<type>(<scope>): <lowercase summary>`.
- **Body** from `.github/pull_request_template.md`: Summary, Why, Changes, Screenshots (for a UI change), Test plan
  with its checklist, Closes. Write there the assumptions you made. No AI attribution line.
- **`Closes #n`** for each issue the pull request completes, one line each.
- **Assignee**: whoever runs the command (`--assignee @me`), never a hard-coded login.
- **Labels**: the area labels of the issue (`frontend`, `backend`, `ux`, `ci`, `release`...), plus `enhancement`,
  `bug` or `documentation` as fits.
- **Milestone**: the issue's, when it has one (`gh issue view <n> --json milestone`).

## Commands

```sh
git push -u origin <branch>
gh pr create --draft --base main --title "<title>" --body-file <body.md> \
  --assignee @me --label <area> --label enhancement [--milestone "<name>"]
```

Write the body in a file, using the template as the skeleton.

## Check

`gh pr view <n> --json isDraft,assignees,labels,milestone,body` shows a draft, an assignee, the labels and the
milestone. Fix what is missing. Then watch the checks (`gh pr checks <n>`), and fix a failure rather than reporting
the pull request ready.
