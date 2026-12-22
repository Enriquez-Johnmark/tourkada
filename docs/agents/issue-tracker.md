# Issue tracker

**`docs/planning/ROADMAP.md` is the list of work items.** It holds their status, scope and acceptance criteria. Don't copy it into GitHub.

GitHub issues in this repository hold smaller tickets, bugs and requests. When a work item is too big for one sitting, `/to-tickets` splits it into issues.

## Conventions

- Start the title with the work item: `W5.2: release seats when a hold expires`. A bug that belongs to no item has no prefix.
- A ticket names what blocks it in its first line: `Blocked by: #12`.
- Close the issue in the commit that finishes it, with `Closes #12` in the commit body.
- When the last ticket of a work item closes, update the item in the roadmap in the same commit.
- The repository is public. An issue never holds personal data, secrets or details of a client company.

## Commands

Use the `gh` CLI. Where `gh issue` is refused, as in some cloud sessions, use the REST API:

| Task | Command |
| --- | --- |
| Create | `gh api repos/{owner}/{repo}/issues -f title='...' -f body='...'` |
| Read | `gh api repos/{owner}/{repo}/issues/<number>` |
| List open | `gh api 'repos/{owner}/{repo}/issues?state=open'` |
| Comment | `gh api repos/{owner}/{repo}/issues/<number>/comments -f body='...'` |
| Add a label | `gh api repos/{owner}/{repo}/issues/<number>/labels -f 'labels[]=...'` |
| Close | `gh api -X PATCH repos/{owner}/{repo}/issues/<number> -f state=closed` |

File issues only in this repository.

## Pull requests

**PRs as a request surface: no.** Work goes straight to `main`.

## When a skill says "publish to the issue tracker"

Create a GitHub issue. For a whole new piece of work, add a work item to the roadmap first.

## When a skill says "fetch the relevant ticket"

A number such as `W5.2` is a work item in the roadmap. A number such as `#12` is a GitHub issue.
