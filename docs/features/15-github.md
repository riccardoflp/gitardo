# GitHub

When the main remote of a repository is on github.com, Gitardo reads its open pull requests and the result of their
checks, shows each beside its branch, opens a branch's pull request or GitHub's page to create one, and offers to create
one after the first push of a branch. Nothing is asked of GitHub before the user first chooses **Load pull requests
from GitHub**; the token is kept in the credential store of the system and sent only to `api.github.com`. The badge
on the labels is `graph.pull-request-badge`; **Open on GitHub** in a comparison is `compare.open-on-github`.

The cards of `hosting.` do the same for the other hosting services a remote can be on, GitLab, Bitbucket, Azure DevOps,
Gitea and Forgejo, and check out a pull request on every service that keeps its commits under a reference, GitHub
included ([D82](../08-decisions.md#d82--pull-requests-on-every-hosting-service-and-checked-out-proposed)). The cards of
`github.` keep their identifiers and stay the functions for GitHub; `compare.open-on-service` is the comparison on the
other services.

### `github.detect-remote` — The repository on GitHub

Works out whether the main remote of the repository is a repository on github.com, and which.

- **Kind**: Derivation
- **Function**: `model::github::detect_remote(remotes: &[Remote]) -> Option<GitHubRepo>`
- **Reads**: `remote.read-remotes`, when a repository is opened and after every change made by `remote.manage`.
- **Uses**: `remote.read-remotes`.

Rules:

- The main remote is `origin` when there is one, otherwise the first remote git lists. No other remote is looked at.
- Its URL, without the spaces around it, is on GitHub when it is one of:
  - `https://github.com/<owner>/<repo>` or `http://github.com/<owner>/<repo>`, with or without a user before the host
    (`https://user@github.com/…`);
  - `ssh://git@github.com/<owner>/<repo>`;
  - `git@github.com:<owner>/<repo>`;

  each with or without `.git` and a `/` at the end. The result is the owner and the repository, `.git` taken off.
- Any other host, GitHub Enterprise included, is not GitHub: no pull request is read, and the entries of this area are
  not offered.
- When the result changes, the pull requests known are forgotten, and are read again on the next occasion.

Acceptance:

- [ ] `https://github.com/owner/app.git`, `git@github.com:owner/app.git` and `ssh://git@github.com/owner/app` all give
      `owner` and `app`.
- [ ] `https://user@github.com/owner/app/` gives `owner` and `app`.
- [ ] `https://gitlab.com/owner/app.git` and `git@example.com:owner/app.git` give nothing.
- [ ] With `upstream` on GitHub and `origin` on another host, the result is nothing: `origin` is the main remote.
- [ ] With only a remote `fork` on GitHub, the result is its repository.
- [ ] Renaming the remote on GitHub to something other than `origin`, when another remote is `origin`, makes the badges
      go.

### `github.token` — Read the GitHub token

Finds the token that `api.github.com` is asked with, without asking the user anything.

- **Kind**: Read
- **Function**: `git::read::github::read_token(git: &Git, request: &TokenRequest) -> Result<Option<Token>, GitError>`
- **Reads**:
  1. The token kept by Gitardo in the credential store of the system, for `github.com`, which the engine reads and hands
     to the function in `TokenRequest::kept`, since `git` does not reach the store.
  2. Only when the request allows it, which only `github.load-pull-requests` does: `git credential fill`, with
     `protocol=https`, `host=github.com` and an empty line on its standard input, and `GIT_TERMINAL_PROMPT=0`, so that
     git never asks in a terminal. The value of `password=` in what it prints is the token; nothing printed, or an exit
     code other than 0, is no token.

The token never appears in the command log, in a message or in an error, and is not written to any file.

- **Extension**: under the extension the token is VS Code's sign-in to GitHub, not the credential store nor
  `git credential fill`: the engine asks it with `host/githubToken`, which `githubToken` in `src/extension/github.ts`
  answers with the session of `vscode.authentication.getSession('github', ['repo'])`, silently, or, with `ask` set,
  which only `github.load-pull-requests` does, after VS Code's sign-in. `githubSession` there tells
  `Controller.refreshPulls` whether VS Code has a session already.

Acceptance:

- [ ] With a token kept in the credential store, it gives it without running git.
- [ ] With none kept and a credential helper that knows `github.com`, a request that allows it runs
      `git credential fill` and gives the password it prints.
- [ ] A request that does not allow it never runs `git credential fill`.
- [ ] With no helper and nothing kept, it gives no token, and no prompt of git shows.
- [ ] The command log at `debug` shows `git credential fill`, never what it printed.

### `github.load-pull-requests` — Load pull requests from GitHub

Reads the open pull requests of the repository for the first time, asking for a GitHub token if none is found, and
keeps that token for the next times.

- **Kind**: Operation
- **Function**: `features::github::load_pull_requests(context, answers) -> Outcome`
- **Entry points**: **Load pull requests from GitHub** in the **…** menu of the header; **Sign in to GitHub** in Quick
  search.
- **Offered when**: the main remote is on GitHub (`github.detect-remote`); in the **…** menu, only then.
- **Reads**: `github.token`, allowed to run `git credential fill`.
- **Asks**: only when no token was found: the token, in an input box titled **GitHub token** that hides what is typed,
  with the prompt **A token that can read the pull requests of `<owner>/<repo>`**; it cannot be empty.
- **Plan**: no step: nothing changes in the repository. The token found or given is kept in the credential store of the
  system, for `github.com`, and `github.read-pull-requests` runs at once, whatever was read last.
- **Danger**: None.
- **Undo**: Nothing to undo: it changes nothing in the repository.
- **After**: the labels of the branches that have an open pull request show it (`graph.pull-request-badge`); from then
  on the pull requests are read again on their own (`github.read-pull-requests`). When GitHub refuses the token (status
  401), the kept token is taken out of the credential store, so that the next **Load pull requests from GitHub** asks
  for one again, and Gitardo says "Could not read pull requests. GitHub answered 401 Unauthorized".
- **Refuses**: when the main remote is not on GitHub, as Quick search may still ask: "The main remote of this
  repository is not on github.com."
- **Uses**: `github.detect-remote`, `github.token`, `github.read-pull-requests`, `graph.pull-request-badge`.
- **Extension**: **Sign in to GitHub**, in the **…** menu of the graph and in Quick search, runs it on the engine,
  whose token is VS Code's sign-in to GitHub (`host/githubToken` with `ask` set, `githubToken` in
  `src/extension/github.ts`): VS Code asks the user to sign in, and no box asks for a token. Backing out of the sign-in
  backs out of the feature, with no message (G4, settled in M48). VS Code keeps the session; nothing is kept in the credential store.
  When the engine's binary is missing, it says so (D49).

Acceptance:

- [ ] No request is sent to `api.github.com`, and `git credential fill` does not run, before **Load pull requests from
      GitHub** or **Sign in to GitHub** is chosen once.
- [ ] With a credential helper that knows `github.com`, it asks nothing, and the badges show.
- [ ] With no token found, it asks for one; backing out sends nothing and keeps nothing.
- [ ] After a restart of Gitardo, the pull requests are read again with the kept token, asking nothing.
- [ ] A token refused by GitHub is not kept, and the next **Load pull requests from GitHub** asks again.
- [ ] In a repository whose main remote is on another host, the **…** menu has no such entry, and the command in Quick
      search says why.

### `github.read-pull-requests` — Read the open pull requests

The open pull requests of the repository on GitHub, each with the result of the checks on its last commit, by the name
of its branch.

- **Kind**: Read
- **Function**: `engine::github::read_pull_requests(http: &Http, request: &PullsRequest) -> Result<PullRequests, GitHubError>`,
  with `engine::github::parse_pull_requests(body: &[u8], owner: &str) -> Result<PullRequests, GitHubError>`
- **Reads**: one `POST https://api.github.com/graphql`, with the headers `Authorization: Bearer <token>`,
  `Content-Type: application/json` and `User-Agent: gitardo-desktop`, and the body
  `{"query": <the query>, "variables": {"owner": <owner>, "repo": <repo>}}`. The query asks, of
  `repository(owner: $owner, name: $repo)`, for `pullRequests(first: 100, states: OPEN, orderBy: {field: UPDATED_AT,
  direction: DESC})`, and of each its `number`, `title`, `url`, `isDraft`, `headRefName`, `headRepositoryOwner { login }`
  and `commits(last: 1) { nodes { commit { statusCheckRollup { state } } } }`.
- **Uses**: `github.token`, `github.detect-remote`, `activity.track`.
- **Extension**: the engine's `read/github.read-pull-requests`, asked by `Controller.refreshPulls` when the repository
  is read and its main remote is on GitHub, only once VS Code has a session for GitHub, so that nothing asks the user
  to sign in (`reads.pullRequests` in `src/engine/reads.ts`); the checks become the badges' colors. Without the
  engine, no pull request is read and no badge is shown.

Rules of the result:

- A pull request whose head repository's owner is not the owner of the repository, compared without regard to case, is
  left out: a pull request from a fork says nothing about the branches here. One with no head repository is left out too.
- Each branch name has one pull request: the first in the list, the one updated last.
- Its checks are **passed** for `SUCCESS`; **failed** for `FAILURE` and `ERROR`; **running** for `PENDING` and
  `EXPECTED`; and none when the last commit has no checks or another state.
- An answer whose status is not 2xx is an error, "GitHub answered `<status>` `<reason>`"; an answer with `errors` is
  an error with the message of the first one.

When it runs:

- At once, from `github.load-pull-requests`.
- After each successful fetch, pull or push of `sync.`, whatever was read last.
- After each read of the repository while it is shown, when a token is kept and the last request is more than 120
  seconds old; never with no token kept.

Only the main remote's repository is asked, and only `api.github.com`. While it runs for more than half a second, the
activity indicator of the status bar says **Reading the pull requests from GitHub** (`activity.track`). An error in a
request made on its own is kept quiet, with a warning line in the command log; one from `github.load-pull-requests` is
said. When the result is the same as before, nothing is drawn again. The pull requests known are forgotten when another
repository is shown.

Acceptance:

- [ ] A recorded answer with pull requests #3 (`feature`, `SUCCESS`), #4 (`fix`, from a fork) and #5 (`feature`,
      updated before #3) gives one entry, `feature` → #3, checks passed.
- [ ] `ERROR` gives failed, `EXPECTED` gives running, no `statusCheckRollup` gives none.
- [ ] A draft pull request is marked draft.
- [ ] A 403 answer gives the error "GitHub answered 403 Forbidden"; a `{"errors":[{"message":"Bad credentials"}]}`
      answer gives "Bad credentials".
- [ ] Two reads of the repository 30 seconds apart send one request, not two.
- [ ] A push that succeeded is followed by a request, even 10 seconds after the last.
- [ ] No request goes to any host but `api.github.com`.

### `github.open-pull-request` — Open or create the pull request of a branch

Opens the pull request of a branch in the browser, or GitHub's page to create one.

- **Kind**: Derivation
- **Function**: `model::github::pull_request_link(input: &PullLinkInput) -> Option<PullLink>`
- **Entry points**: in the context menu of a local branch, **Open pull request #`<number>`**, or **Create pull
  request…** when it has none; in the context menu of a remote branch, **Open pull request #`<number>`**; a click on the
  badge of a label (`graph.pull-request-badge`).
- **Offered when**: the main remote is on GitHub. For a local branch: it has an upstream that is not gone, and the name
  that upstream has on its remote is the name looked up. For a remote branch: only when a pull request is known for its
  name without its remote; there is no **Create pull request…** on a remote branch.
- **Uses**: `github.read-pull-requests`, `github.detect-remote`.
- **Extension**: the same entries in the graph's menus and its badges; `Commands.openPullRequest` opens the address
  of the pull request the engine read, or asks the engine for the page that creates one (`read/hosting.web-link`,
  `hosting.web-links`), and opens it with `vscode.env.openExternal`. It changes nothing and runs no git.

Rules:

- A branch with an open pull request known: the address of that pull request, as GitHub gave it.
- Otherwise: `https://github.com/<owner>/<repo>/compare/<branch>?expand=1`, where each part of the branch name between
  `/` is percent-encoded and the `/` are kept: GitHub's page to open a pull request of that branch.
- The address opens in the browser of the system; nothing changes in the repository, and nothing is logged.

Acceptance:

- [ ] `feature`, following `origin/feature`, with pull request #12 known, has **Open pull request #12**, which opens its
      address.
- [ ] `feature/login` with no pull request has **Create pull request…**, which opens
      `https://github.com/owner/app/compare/feature/login?expand=1`.
- [ ] A branch named `fix#1` opens `…/compare/fix%231?expand=1`.
- [ ] A local branch with no upstream, or whose upstream is gone, has neither entry.
- [ ] `origin/feature` with no pull request known has no entry; with #7 known, **Open pull request #7**.
- [ ] Before the pull requests are loaded, a pushed branch has **Create pull request…**.

### `github.offer-after-push` — Offer to create a pull request after the first push

The first push of a branch is when a pull request is usually wanted: Gitardo offers to open GitHub's page to create it.

- **Kind**: Derivation
- **Function**: `model::github::offer_after_push(input: &PushOutcome) -> Option<Notice>`
- **Entry points**: after `sync.push`, `sync.push-force-with-lease` or `sync.push-force`.
- **Uses**: `github.open-pull-request`, `github.detect-remote`.
- **Extension**: `Commands.afterSync` derives it in TypeScript once a push of the engine gave the branch its upstream,
  and says **Pushed \<branch\>.** with **Create Pull Request**, which opens the address of `github.open-pull-request`.

Rules:

- It offers only when the push succeeded, a branch is checked out, that branch had no upstream before the push (so that
  the push set it), the main remote is on GitHub, and no open pull request is known for the branch's name.
- The notice says "Pushed `<branch>`." with **Create pull request**, which opens what `github.open-pull-request` gives
  for the branch: the page to create one.
- Otherwise it offers nothing.

Acceptance:

- [ ] Pushing a new branch `feature` to `origin` on GitHub shows "Pushed feature." with **Create pull request**, which
      opens `https://github.com/<owner>/<repo>/compare/feature?expand=1`.
- [ ] A second push of the same branch shows nothing.
- [ ] Pushing a new branch in a repository whose main remote is not on GitHub shows nothing.
- [ ] A push that failed shows nothing.

### `hosting.detect-remote` — The hosting service of the main remote

Works out which hosting service the main remote of the repository is on, GitHub, GitLab, Bitbucket, Azure DevOps, Gitea or
Forgejo, and the project there, so that its pull requests can be opened, created, compared and checked out.

- **Kind**: Derivation
- **Function**: `model::hosting::detect_remote(remotes: &[Remote], known: &KnownHosts) -> Option<HostingRepo>`
- **Reads**: `remote.read-remotes`, when a repository is opened and after every change made by `remote.manage`.
- **Settings**: `hosting.selfHosted`.
- **Uses**: `remote.read-remotes`, `github.detect-remote`.
- **Extension**: the engine's, read with `read/hosting.detect-remote` (`Controller.detectHosting`) when a repository is
  opened, after **Manage Remotes** and when `gitardo.hosting.selfHosted` changes, and sent to the views with the state
  of the repository (`RepoState.hosting`), for GitHub too.

Rules:

- The main remote is the one of `github.detect-remote`: `origin` when there is one, otherwise the first remote git
  lists.
- Its URL, without the spaces around it, is split into a host name and a path: `https://[user@]host[:port]/path`,
  `http://…`, `ssh://[user@]host[:port]/path` and `[user@]host:path`; `.git` and a `/` at the end are taken off. The
  port of an `ssh` URL is not that of the web and is dropped; that of an `https` URL is kept.
- The host name decides the service and the project:
  - `github.com`: GitHub, `<owner>/<repo>`, what `github.detect-remote` gives, which stays the function for it;
  - `gitlab.com`: GitLab, the whole path of the project, its groups and subgroups included (`group/sub/app`);
  - `bitbucket.org`: Bitbucket, `<workspace>/<repo>`;
  - `dev.azure.com` (`https://[<org>@]dev.azure.com/<org>/<project>/_git/<repo>`), `ssh.dev.azure.com`
    (`git@ssh.dev.azure.com:v3/<org>/<project>/<repo>`) and `<org>.visualstudio.com`
    (`https://<org>.visualstudio.com/[DefaultCollection/]<project>/_git/<repo>`): Azure DevOps, the organization,
    the project and the repository, on the web at `https://dev.azure.com/<org>/<project>/_git/<repo>`;
  - `codeberg.org`: Forgejo, `<owner>/<repo>`;
  - a host name of `hosting.selfHosted`, with the service it is given there, `gitlab`, `gitea` or `forgejo` (whose
    pages are Gitea's; `forgejo` only names it so in the menus), and the address of its web pages when it is given,
    otherwise `https://<host>`, with the port of an `https` URL, and `http` for a remote reached by `http` (Q1155);
    the path of a GitLab has two parts or more, that of a Gitea or a Forgejo two;
  - any other host name: nothing, and none of the entries of this area is offered.
- The result is the service, the address of the project on the web (`https://gitlab.com/group/sub/app`), its path there,
  the host name of its pages, which its API is asked at and its token kept for, the name of the remote and the URL it
  is fetched from. The branch `refs/remotes/<remote>/HEAD` names is read beside it, for `hosting.web-links`.
- When the result changes, the pull requests known are forgotten, as for `github.detect-remote`.

Acceptance:

- [ ] `git@gitlab.com:group/sub/app.git` gives GitLab, `group/sub/app`, at `https://gitlab.com/group/sub/app`.
- [ ] `https://bitbucket.org/team/app.git` and `git@bitbucket.org:team/app.git` give Bitbucket, `team/app`.
- [ ] `https://org@dev.azure.com/org/Project/_git/app` and `git@ssh.dev.azure.com:v3/org/Project/app` both give Azure
      DevOps, at `https://dev.azure.com/org/Project/_git/app`.
- [ ] `https://codeberg.org/owner/app.git` gives Forgejo, `owner/app`.
- [ ] `ssh://git@git.example.com:2222/team/app.git` gives nothing; with `hosting.selfHosted` naming `git.example.com` as
      `gitlab`, it gives GitLab at `https://git.example.com/team/app`.
- [ ] `https://github.com/owner/app.git` gives GitHub, `owner/app`, as `github.detect-remote` does.

### `hosting.web-links` — The pages of a hosting service

The addresses of the pages of a hosting service that Gitardo opens in the browser: a pull request, the page that creates one for
a branch, and the comparison of two sides.

- **Kind**: Derivation
- **Function**: `model::hosting::web_link(repo: &HostingRepo, page: &HostingPage) -> String`
- **Uses**: `hosting.detect-remote`; by `hosting.open-pull-request`, `hosting.offer-after-push` and `compare.open-on-service`.
- **Extension**: the engine's, in the follow-up `openUrl` the extension opens with `vscode.env.openExternal`, and the
  page that creates a pull request asked with `read/hosting.web-link`.

Rules, `<web>` being the address of the project on the web (`hosting.detect-remote`) and each part of a branch name
between `/` percent-encoded, the `/` kept, as `github.open-pull-request` does:

| Service | Pull request `<n>` | Create one for `<branch>` | Compare `<a>` with `<b>` |
| --- | --- | --- | --- |
| GitHub | `<web>/pull/<n>` | `<web>/compare/<branch>?expand=1` | `<web>/compare/<a>...<b>`, `..` for everything that differs |
| GitLab | `<web>/-/merge_requests/<n>` | `<web>/-/merge_requests/new?merge_request%5Bsource_branch%5D=<branch>` | `<web>/-/compare/<a>...<b>`, with `?straight=true` for everything that differs |
| Bitbucket | `<web>/pull-requests/<n>` | `<web>/pull-requests/new?source=<branch>` | `<web>/branches/compare/<b>%0D<a>`, since they diverged only |
| Azure DevOps | `<web>/pullrequest/<n>` | `<web>/pullrequestcreate?sourceRef=<branch>` | `<web>/branchCompare?baseVersion=GB<a>&targetVersion=GB<b>`, `GC<hash>` for a commit |
| Gitea, Forgejo | `<web>/pulls/<n>` | `<web>/compare/<default branch>...<branch>` | `<web>/compare/<a>...<b>`, since they diverged only |

- GitHub's are those `github.open-pull-request` and `compare.open-on-github` open, which keep making them.
- `<default branch>` is the branch `refs/remotes/<remote>/HEAD` names, `main` when the repository does not have it.
- The addresses were taken from the pages of each service as they are in November 2026; each is opened by hand on the service
  before the release that brings it (Q1156).

Acceptance:

- [ ] On GitLab, the page to create a merge request for `feature/login` is
      `https://gitlab.com/group/app/-/merge_requests/new?merge_request%5Bsource_branch%5D=feature/login`.
- [ ] On Azure DevOps, merge request 7 is `https://dev.azure.com/org/Project/_git/app/pullrequest/7`.
- [ ] On Bitbucket, comparing `main` with `feature` since they diverged gives
      `https://bitbucket.org/team/app/branches/compare/feature%0Dmain`.
- [ ] A branch named `fix#1` is `fix%231` on every service.

### `hosting.open-pull-request` — Open or create the pull request of a branch, on another hosting service

What `github.open-pull-request` does for GitHub, on the other services: opens the merge request of a branch on GitLab, or
the page of the service that creates a pull request for it.

- **Kind**: Derivation
- **Function**: `model::hosting::pull_request_link(input: &HostingPullLinkInput) -> Option<PullLink>`
- **Entry points**: in the context menu of a local branch, on GitLab **Open merge request !`<number>`** or **Create
  merge request…** when it has none known; on Bitbucket, Azure DevOps, Gitea and Forgejo **Create pull request…**,
  since nothing is read of their pull requests (Q1157); a click on the number of a merge request on a label
  (`graph.pull-request-badge`).
- **Offered when**: the main remote is on one of those services (`hosting.detect-remote`), and, as in
  `github.open-pull-request`, the branch has an upstream that is not gone on that remote; for a remote branch, only
  **Open merge request** when one is known for its name.
- **Uses**: `hosting.detect-remote`, `hosting.web-links`, `hosting.read-merge-requests`, `github.open-pull-request`.
- **Extension**: the same entries in the menus of the branches (`pullEntry` in `src/webview/menus.ts`) and on the labels
  of the graph; `Commands.openPullRequest` opens the address of the merge request known, or asks the engine for the
  page that creates one (`read/hosting.web-link`), and opens it with `vscode.env.openExternal`.

Rules:

- On GitHub, nothing: `github.open-pull-request` stays the function there.
- A branch with an open merge request known: the address GitLab gave for it.
- Otherwise: the page that creates one, from `hosting.web-links`, for the name the upstream has on its remote.
- GitLab names them **merge requests** and numbers them `!<n>`; the other services **pull requests** and `#<n>`.
- The address opens in the browser of the system; nothing changes in the repository, and nothing is logged.

Acceptance:

- [ ] On GitLab, `feature` following `origin/feature` with merge request !12 known has **Open merge request !12**,
      which opens its address.
- [ ] On GitLab, `feature` with none known has **Create merge request…**, which opens the page of `hosting.web-links`.
- [ ] On Bitbucket, a pushed branch has **Create pull request…** and no **Open pull request** entry.
- [ ] A branch with no upstream has neither entry, on any service.

### `hosting.offer-after-push` — Offer to create a pull request after the first push, on another hosting service

What `github.offer-after-push` does for GitHub, on the other services.

- **Kind**: Derivation
- **Function**: `model::hosting::offer_after_push(input: &HostingPushOutcome) -> Option<Notice>`
- **Entry points**: after `sync.push`, `sync.push-force-with-lease` or `sync.push-force`.
- **Uses**: `hosting.open-pull-request`, `hosting.detect-remote`, `github.offer-after-push`.
- **Extension**: `Commands.afterSync` offers **Create Merge Request** on GitLab, **Create Pull Request** elsewhere,
  after the first push of a branch with none known, on every service the engine found, and opens what
  `Commands.openPullRequest` opens.

Rules: those of `github.offer-after-push`, the main remote being on GitLab, Bitbucket, Azure DevOps, Gitea or Forgejo:
"Pushed `<branch>`." with **Create merge request** on GitLab and **Create pull request** on the others, which opens
what `hosting.open-pull-request` gives for the branch. On GitHub, `github.offer-after-push` offers it.

Acceptance:

- [ ] Pushing a new branch `feature` to `origin` on GitLab shows "Pushed feature." with **Create merge request**.
- [ ] A second push of the same branch shows nothing.
- [ ] On GitLab, with merge request !3 known for `feature`, the first push shows nothing.

### `hosting.token` — Read the token of a GitLab

Finds the token that the API of a GitLab is asked with, as `github.token` finds GitHub's, without asking the user
anything.

- **Kind**: Read
- **Function**: `git::read::hosting::read_token(git: &Git, request: &HostingTokenRequest) -> Result<Option<Token>, GitError>`
- **Reads**:
  1. The token kept by Gitardo in the credential store of the system for its host name, which the engine reads and hands
     to the function in `HostingTokenRequest::kept`.
  2. Only when the request allows it, which only `hosting.load-merge-requests` does: `git credential fill`, with
     `protocol=https`, `host=<host>` and an empty line on its standard input, and `GIT_TERMINAL_PROMPT=0`. The value of
     `password=` is the token; nothing printed, or an exit code other than 0, is no token.
- **Uses**: `github.token`, whose rules it follows.
- **Extension**: VS Code has no sign-in to GitLab of its own; the engine asks the extension with the host question of
  the token, `host/githubToken` naming the host name (since 1.11, Q1505), which the extension answers from its secret
  storage (`ExtensionContext.secrets`), under `hosting.token:<host>`, and, when it is asked to, with an input box titled
  **GitLab token** that hides what is typed, keeping what is typed (Q1159; `tokenOfHost` in `src/extension/github.ts`).

The token never appears in the command log, in a message or in an error, and is not written to any file. A password
that a credential helper gives in place of a token is refused by GitLab's API, and `hosting.load-merge-requests` then
asks for a token.

Acceptance:

- [ ] With a token kept for `gitlab.com`, it gives it without running git.
- [ ] With none kept and a credential helper that knows `gitlab.com`, a request that allows it runs
      `git credential fill` with `host=gitlab.com` and gives the password it prints.
- [ ] A request that does not allow it never runs `git credential fill`.
- [ ] The token of one host name is never given for another.

### `hosting.load-merge-requests` — Load merge requests from GitLab

Reads the open merge requests of the project for the first time, asking for a token of GitLab if none is found, and
keeps that token for the next times.

- **Kind**: Operation
- **Function**: `features::hosting::load_merge_requests(context, answers) -> Outcome`
- **Entry points**: **Load merge requests from GitLab** in the **…** menu of the header; **Sign in to GitLab** in
  Quick search.
- **Extension**: **Load merge requests from GitLab** in the **…** menu of the graph and **Gitardo: Sign In to GitLab**
  in the Command Palette, run on the engine; the token is asked in VS Code's input box and kept in the secret storage of
  the extension (`hosting.token`). When the engine's binary is missing, it says so (D49).
- **Offered when**: the main remote is on GitLab (`hosting.detect-remote`); in the **…** menu, only then.
- **Reads**: `hosting.token`, allowed to run `git credential fill`.
- **Asks**: only when no token was found: the token, in an input box titled **GitLab token** that hides what is
  typed, with the prompt **A personal access token of `<host>` with the scope `read_api`**; it cannot be empty.
- **Plan**: no step: nothing changes in the repository. The token found or given is kept in the credential store of the
  system for its host name, and `hosting.read-merge-requests` runs at once.
- **Danger**: None.
- **Undo**: Nothing to undo: it changes nothing in the repository.
- **After**: the labels of the branches that have an open merge request show its number (`graph.pull-request-badge`);
  from then on they are read again on their own. When GitLab refuses the token (status 401), the kept token is taken
  out of the store and Gitardo says "Could not read merge requests. GitLab answered 401 Unauthorized".
- **Refuses**: "The main remote of this repository is not on a GitLab." when Quick search asks it elsewhere.
- **Uses**: `hosting.detect-remote`, `hosting.token`, `hosting.read-merge-requests`, `graph.pull-request-badge`,
  `github.load-pull-requests`, whose rules it follows.

Acceptance:

- [ ] No request is sent to GitLab, and `git credential fill` does not run, before **Load merge requests from
      GitLab** or **Sign in to GitLab** is chosen once.
- [ ] With no token found, it asks for one; backing out sends nothing and keeps nothing.
- [ ] A token refused by GitLab is not kept, and the next **Load merge requests from GitLab** asks again.
- [ ] In a repository whose main remote is on GitHub, the **…** menu has no such entry.

### `hosting.read-merge-requests` — Read the open merge requests of GitLab

The open merge requests of the project on GitLab, each with the state of the pipeline of its last commit, by the name
of its branch: what `github.read-pull-requests` gives for GitHub, for the same labels.

- **Kind**: Read
- **Function**: `engine::hosting::read_merge_requests(http: &Http, request: &MergeRequestsRequest) -> Result<PullRequests, HostingError>`,
  with `engine::hosting::parse_merge_requests(body: &[u8]) -> Result<PullRequests, HostingError>`
- **Reads**: one `POST https://<host>/api/graphql` (under the address of the pages of a GitLab of one's own when
  `hosting.selfHosted` gives one with a path: `https://git.example.com/gitlab/api/graphql`), with the headers `Authorization: Bearer <token>`,
  `Content-Type: application/json` and `User-Agent: gitardo-desktop`, and a query that asks of
  `project(fullPath: $path)` for `mergeRequests(state: opened, first: 100, sort: UPDATED_DESC)`, and of each its `iid`,
  `title`, `webUrl`, `draft`, `sourceBranch`, `sourceProjectId`, `targetProjectId` and `headPipeline { status }`.
- **Uses**: `hosting.token`, `hosting.detect-remote`, `activity.track`, `github.read-pull-requests`, whose rules of when it
  runs it follows.
- **Extension**: the engine's read, `read/github.read-pull-requests` answering the merge requests when the main remote
  is on a GitLab, asked by the extension as it asks for the pull requests of GitHub, with the token it keeps for the
  host name, so that nothing asks the user (`Controller.refreshPulls`, `src/engine/reads.ts`); a token the GitLab
  refuses is forgotten, and the next sign-in asks for another.

Rules of the result:

- A merge request whose source project is not its target project comes from a fork and is left out, as
  `github.read-pull-requests` leaves out those of GitHub.
- Each branch name has one merge request, the one updated last.
- The pipeline is **passed** for `SUCCESS`; **failed** for `FAILED`; **running** for `CREATED`,
  `WAITING_FOR_RESOURCE`, `PREPARING`, `PENDING`, `RUNNING` and `SCHEDULED`; none for any other state or no pipeline.
- An answer whose status is not 2xx is an error, "GitLab answered `<status>` `<reason>`"; one with `errors`, the message
  of the first.
- Only the GitLab of the main remote is asked, and while it runs for more than half a second the activity indicator says
  **Reading the merge requests from GitLab**.

Acceptance:

- [ ] A recorded answer with !3 (`feature`, `SUCCESS`), !4 (`fix`, from a fork) and !5 (`feature`, updated before !3)
      gives one entry, `feature` → !3, passed.
- [ ] `PENDING` gives running, `CANCELED` gives none, a draft is marked draft.
- [ ] A 401 answer gives "GitLab answered 401 Unauthorized".
- [ ] No request goes to any host name but that of the main remote.

### `hosting.read-pull-request-list` — Read the open pull requests to pick from

The open pull requests of the repository, those from forks included, with their number, title, author and branch, for
the pick of `hosting.checkout-pull-request`.

- **Kind**: Read
- **Function**: `engine::hosting::read_pull_request_list(http: &Http, request: &PullListRequest) -> Result<Vec<PullListEntry>, HostingError>`
- **Reads**:
  - GitHub: the request of `github.read-pull-requests`, its query asking also for `author { login }`,
    `isCrossRepository` and `headRepository { nameWithOwner }`, and leaving no pull request out;
  - GitLab: the request of `hosting.read-merge-requests`, asking also for `author { username }` and
    `sourceProject { fullPath }`, and leaving none out;
  - Gitea, Forgejo, Bitbucket and Azure DevOps: nothing is read (Q1157).

  The token is the one kept for the service, read without running git's credential helper; with none, nothing is read
  and the pick says "Sign in to `<service>` to list the open pull requests." (Q1503)
- **Uses**: `github.token`, `hosting.token`, `github.read-pull-requests`, `hosting.read-merge-requests`.
- **Extension**: the engine's read, asked by the extension for its quick pick.

It is read each time the pick opens, and is not kept.

Acceptance:

- [ ] A recorded answer of GitHub with #3 from the repository and #4 from the fork `contributor/app` gives both, #4
      with `contributor/app` and its branch.
- [ ] A recorded answer of GitLab gives each merge request with its author and its source project.
- [ ] On Bitbucket it reads nothing and gives an empty list.

### `hosting.checkout-pull-request` — Check out a pull request

Checks out the commits of a pull request in a local branch, also one from a fork, to try it or review it.

- **Kind**: Operation
- **Function**: `features::hosting::checkout_pull_request(context, answers) -> Outcome`
- **Entry points**: **Check out a pull request…** (**Check out a merge request…** on GitLab) in Quick search and in the
  **…** menu of the header; **Check out pull request #`<n>`** in the context menu of a remote branch whose label shows a
  pull request (`graph.pull-request-badge`), in the timeline and in the branch rail.
- **Extension**: **Gitardo: Check Out Pull Request…** in the Command Palette and in the **…** menu of the graph, and the
  entry on the remote branch (`remoteBranchMenu` in `src/webview/menus.ts`), sending `feature/run` of
  `hosting.checkout-pull-request` to Gitardo's engine (`Controller.runOnEngine` in `src/extension/controller.ts`); the
  pick is a quick pick with a box to type in, the name an input box checked with `question/validate`. When the engine's
  binary is missing, it says so (D49).
- **Offered when**: the main remote is on GitHub, GitLab, Gitea or Forgejo, which keep the commits of each pull request
  under a reference of their own; no merge, rebase, cherry-pick, revert, patch or bisect is under way.
- **Asks**:
  1. From Quick search and the header: a search titled **Check out a pull request** (**merge request**), with the
     placeholder **Pick one, or type its number**: the open ones (`hosting.read-pull-request-list`), newest first, each
     `#12 Add the parser` described with its author and its branch, `contributor:fix-parser` for one from a fork. A
     number typed, `12`, `#12` or `!12`, is taken whether or not it is listed; on Gitea and Forgejo, where nothing is
     listed, it is the only way. In the window, the number not listed is typed after **Type its number…**, the last
     choice of the pick, in a box with the placeholder `#12` (`!12` on GitLab), which comes at once when nothing is
     listed and says why (Q1500).
  2. For a pull request from a fork, or one whose branch is not known: the name of the local branch, in an input box
     titled **Check out #`<n>` as**, starting from `<owner of the fork>/<branch>`, or `pull/<n>` (`merge-request/<n>`
     on GitLab) when the branch is not known (Q1151); checked by `branch.validate-name`. A name a local branch has is
     taken, and the box says "`<name>` exists: it is brought up to the pull request if it can be fast-forwarded."
- **Reads**: `hosting.read-pull-request-list` for the pick; the state of the repository, for the local branches and the
  worktrees that have them.
- **Plan**:
  - A pull request from a branch of the repository itself: `git fetch <remote> <branch>`, which brings its remote
    branch up to date, then the plan of `branch.checkout-remote` for `<remote>/<branch>`, so that the local branch
    follows it and a push goes to the pull request.
  - From a fork, or not known: `git fetch <remote> refs/pull/<n>/head:refs/heads/<name>` on GitHub, Gitea and Forgejo,
    `git fetch <remote> refs/merge-requests/<n>/head:refs/heads/<name>` on GitLab, which git refuses when the branch
    `<name>` would not be fast-forwarded; then `git checkout <name>`, then the update of the submodules
    (`submodule.update-on-checkout`).
  - When `<name>` is the branch checked out: `git pull --ff-only --no-rebase <remote> refs/pull/<n>/head` (or the
    reference of GitLab), and no checkout.
  - A pull request from a branch of the repository whose local branch exists already is fetched as one from a fork,
    into that branch, which keeps its upstream (Q1502).
- **Danger**: None, or Confirm when the update of the submodules would leave commits behind.
- **Undo**: By the reflog: Undo checks out again what was checked out before (`undo.last`); the branch stays, and
  `branch.delete` removes it.
- **After**: the tip of the pull request is selected; for one from a fork, Gitardo says "Checked out #`<n>` as
  `<name>`. It has no upstream: a push would make a branch `<name>` on `<remote>`." (Q1152)
- **On failure**: when the service has no pull request of that number, git's "couldn't find remote ref
  refs/pull/`<n>`/head" is said under **Check out pull request #`<n>`** (Q1501); when the branch would not be
  fast-forwarded, git's refusal is shown and nothing changed.
- **Refuses**: *Finish or abort the `<operation>` first.*; *End the bisect first.*; "`<name>` is checked out in
  another worktree: check out the pull request there." when it is. What is typed in the pick and is neither a pull
  request listed nor a number is refused while it is typed: "Type the number of a pull request".
- **Settings**: `submodules.updateOnCheckout`.
- **Uses**: `hosting.detect-remote`, `hosting.read-pull-request-list`, `branch.checkout-remote`, `branch.validate-name`,
  `branch.delete`, `submodule.update-on-checkout`, `graph.pull-request-badge`, `undo.last`, `sync.push`.

Acceptance:

- [ ] On GitHub, #4 from the fork `contributor/app`, branch `fix-parser`, proposes `contributor/fix-parser`, and runs
      `git fetch origin refs/pull/4/head:refs/heads/contributor/fix-parser` and
      `git checkout contributor/fix-parser`; the tip of #4 is selected.
- [ ] On GitLab, `!7` typed runs `git fetch origin refs/merge-requests/7/head:refs/heads/merge-request/7`.
- [ ] #3 from the branch `feature` of the repository runs `git fetch origin feature`, then
      `git checkout --track origin/feature`, and `feature` follows `origin/feature` after.
- [ ] Checking out #4 again after the fork pushed more commits brings `contributor/fix-parser` up to them.
- [ ] A number with no pull request says so, and no branch is made.
- [ ] Undo right after goes back to the branch checked out before.
- [ ] On Bitbucket, neither entry is offered.
- [ ] Extension: **Gitardo: Check Out Pull Request…**, `4` typed, runs the same fetch and checkout in the engine, and
      the log has them.

## The checks of a commit and the review comments of a pull request

Once the pull requests are loaded, Gitardo also reads, of the same repository and with the same token, how the checks
of the commits in sight went, and what the reviewers wrote on the lines of the pull request of the branch checked
out. It shows both and writes nothing to GitHub
([D100](../08-decisions.md#d100--checks-and-review-comments-are-read-from-github-and-shown-as-marks-with-hints-read-only-proposed)).

### `github.read-commit-checks` — Read the checks of commits

How the checks of some commits went on GitHub, each check by its name.

- **Kind**: Read
- **Function**: `engine::github::read_commit_checks(http: &Http, request: &ChecksRequest) -> Result<CommitChecks, GitHubError>`,
  with `engine::github::parse_commit_checks(body: &[u8], commits: &[CommitId]) -> Result<CommitChecks, GitHubError>`
- **Reads**: one `POST https://api.github.com/graphql`, with the headers of `github.read-pull-requests`. The query
  asks, of `repository(owner: $owner, name: $repo)`, for each of the first 50 commits of the request,
  `c<i>: object(oid: "<hash>")`, and of each, when it is a commit, `statusCheckRollup { state contexts(first: 50) {
  nodes } }`, each node a check run with its `name`, `status`, `conclusion` and `detailsUrl`, or a commit status with
  its `context`, `state` and `targetUrl`. A hash that is not 40 or 64 hexadecimal digits is not asked.
- **Uses**: `github.token`, `github.detect-remote`, `github.checks-to-ask`.
- **Extension**: the engine's `read/github.read-commit-checks` (since 1.21), asked by `RepositorySession.readChecks`
  for the commits a graph asks for (`reads.commitChecks` in `src/engine/reads.ts`), with the token of VS Code's
  sign-in to GitHub, asked without asking the user to sign in (`host/githubToken` with `ask` false); with no session
  it answers that there is no token, and nothing is sent.

Rules of the result:

- Each commit asked has an answer. Its state is what `statusCheckRollup` says, as `github.read-pull-requests` reads
  it: **passed**, **failed**, **running**, or none; a commit GitHub does not have, or one with no checks, has none
  and no check.
- A check run is **running** while its `status` is not `COMPLETED`; then **passed** for `SUCCESS`, **skipped** for
  `NEUTRAL` and `SKIPPED`, and **failed** for any other conclusion. A commit status is **passed** for `SUCCESS`,
  **failed** for `FAILURE` and `ERROR`, **running** for `PENDING` and `EXPECTED`.
- Each check has its name, and its page on GitHub when GitHub gives one that starts with `https://`.
- The errors are those of `github.read-pull-requests`: "GitHub answered `<status>` `<reason>`", or the message of the
  first of `errors` when the answer has no `data`.

Acceptance:

- [ ] A recorded answer with a commit whose two check runs passed, one with a check run that failed, and one GitHub
      does not have gives passed with both names, failed, and none with no check.
- [ ] A check run `IN_PROGRESS` is running, `TIMED_OUT` and `CANCELLED` are failed, `SKIPPED` and `NEUTRAL` are
      skipped.
- [ ] A commit status is listed by its context, with its target as its page.
- [ ] The request is one `POST` to `api.github.com` with the token in a header only, names each hash once, and asks
      for the first 50 of 51 commits.
- [ ] A 403 answer gives "GitHub answered 403 Forbidden".
- [ ] Extension: `read/github.read-commit-checks` asks the host for the token of `github.com` with `ask` false, and
      with none answers `noToken` and sends nothing.

### `github.checks-to-ask` — Which commits to ask the checks of

Says which commits GitHub is asked about now, so that it is asked little: those in sight that are not known yet.

- **Kind**: Derivation
- **Function**: `model::github::checks_to_ask(input: &ChecksWanted) -> Vec<CommitId>`
- **Uses**: by `github.check-mark`, with what `github.read-commit-checks` answered before.
- **Extension**: `checksToAsk` in `src/shared/checks.ts`, the same rules in TypeScript, asked by the graph for the
  rows it draws (`CommitList.tsx`).

Rules:

- The commits are those of the rows the timeline draws, the commit selected first; a stash, the draft and a fold are
  not commits to ask.
- A commit known not to be pushed (`graph.unpushed`) is not asked.
- A commit whose answer was passed or failed is never asked again while its repository is shown. One whose checks
  run is asked again when its answer is 60 seconds old, one with none when it is 300 seconds old.
- At most 50 commits, in the order of the rows.
- None while a request runs, none for 120 seconds after one that failed, and none while the pull requests are not
  loaded: the main remote is not on GitHub, or no token is kept.

Acceptance:

- [ ] Of five commits in sight, two answered passed, the other three are asked, the one selected first.
- [ ] A commit not pushed is not asked.
- [ ] A commit whose checks ran 59 seconds ago is not asked, and is asked at 60; one with none is asked at 300.
- [ ] Of 60 commits in sight never asked, the first 50 are asked.
- [ ] Nothing is asked while a request runs, nor 119 seconds after one that failed.

### `github.check-mark` — The checks of a commit, on its row

A commit that has checks on GitHub says how they went on its row of the timeline.

- **Kind**: View
- **Function**: `views::github::check_mark_view(state: &CheckMark, ui) -> Vec<Intent>`
- **Entry points**: the rows of the timeline, on two lines and on one (`graph.compact-rows`).
- **Reads**: `github.read-commit-checks`, for the commits `github.checks-to-ask` gives, one request at a time.
- **Uses**: `github.read-commit-checks`, `github.checks-to-ask`, `github.load-pull-requests`, `graph.view`.
- **Extension**: `CheckMark` of `src/webview/Checks.tsx`, after the message of a row of the graph
  (`CommitRows.tsx`), with the Codicons `check`, `error` and `clock`; the graph asks with `getChecks` for the rows it
  draws (`useChecks`), and the extension answers each graph with what the engine read, or that nothing was read. What
  is not passed or failed is forgotten when the pull requests are read again.

- After the message of the commit, an icon in the color of the state of its checks: a check for passed, a cross in
  a circle for failed, an hourglass for running, in the colors `graph.pull-request-badge` has for the same states. A
  commit with no checks, or not asked yet, has none.
- Its hint is **Checks on GitHub:** and the count of each state that has some, failed first: `Checks on GitHub: 1
  failed, 1 running, 3 passed`; skipped checks are counted last.
- It takes no click: a click on it selects its row, whose details list the checks (`github.checks-in-details`).
- Nothing is asked before **Load pull requests from GitHub** kept a token. A request that fails is a warning line
  in the Command log, "Could not read the checks. `<what GitHub said>`", and nothing is said; a 401 takes the token
  out, as in `github.read-pull-requests`.
- The answers are forgotten when another repository is shown; those that are not passed or failed are forgotten
  after a fetch, a pull or a push that ran.

Acceptance:

- [ ] After the pull requests are loaded, a commit whose checks failed has the mark of failure after its message,
      with the hint `Checks on GitHub: 1 failed, 1 passed`, and a commit with none has no mark.
- [ ] Before the pull requests are loaded, no request for the checks is sent and no row has a mark.
- [ ] The rows in sight are asked for in one request, and drawing them again sends none.
- [ ] A request that fails says nothing, leaves a warning line in the Command log, and no row has a mark.
- [ ] The mark is drawn on a row on one line too.
- [ ] The mark of each state matches its snapshots in each theme.
- [ ] Extension: a row whose commit failed its checks has the mark with its hint; with no sign-in to GitHub, the
      graph sends no request for the checks.

### `github.checks-in-details` — The checks of a commit, by name

The details of a commit that has checks on GitHub list them by name, each with how it went.

- **Kind**: View
- **Function**: `views::github::checks_in_details_view(state: &ChecksInDetails, ui) -> Vec<Intent>`
- **Entry points**: selecting a commit in the timeline.
- **Uses**: `github.read-commit-checks`, `github.checks-to-ask`, `details.show`.
- **Extension**: `ChecksLines` of `src/webview/Checks.tsx`, in the details beside the graph (`Detail.tsx`), under
  **Signature**.

- Under the lines about the commit, a line **Checks** with the icon of their state and the count of each state:
  `1 failed, 3 passed`.
- Under it, a line for each check: the icon of its state in its color and its name. Those that failed come first,
  then those that run, those that passed and those skipped, each group in the order GitHub gave. A click on a check
  that has a page opens it in the browser.
- The first 10 are listed; when there are more, a last line says **and `<n>` more**.
- A commit with no checks, a stash and the draft have no line. The commit selected is asked for with the rows in
  sight (`github.checks-to-ask`), so the lines come a moment after the rest, under what is there already.

Acceptance:

- [ ] A commit with one check failed and two passed shows **Checks** `1 failed, 2 passed`, then the failed check
      first, each by its name.
- [ ] A click on a check opens its page on GitHub.
- [ ] A commit with 12 checks lists 10 and says **and 2 more**.
- [ ] A commit with no checks has no line **Checks**.
- [ ] The lines match their snapshots in each theme.
- [ ] Extension: the details of a commit with checks have the line **Checks** with its count and each check by
      name, a link when it has a page.

### `github.read-review-comments` — Read the review comments of a pull request

The threads of review comments of one pull request, each with the line it is about, and the commits of the pull
request.

- **Kind**: Read
- **Function**: `engine::github::read_review_comments(http: &Http, request: &ReviewRequest) -> Result<ReviewComments, GitHubError>`,
  with `engine::github::parse_review_comments(body: &[u8]) -> Result<ReviewComments, GitHubError>`
- **Reads**: one `POST https://api.github.com/graphql`, with the headers of `github.read-pull-requests` and the
  variables `owner`, `repo` and `number`. The query asks, of `pullRequest(number: $number)`, for
  `commits(first: 250) { nodes { commit { oid } } }` and `reviewThreads(first: 100)`, and of each thread its
  `isResolved`, `isOutdated`, `path`, `line`, `originalLine`, `diffSide`, the `diffHunk` of its first comment, and of
  its first 30 comments the `author { login }`, `body`, `createdAt` and `url`.
- **Uses**: `github.token`, `github.detect-remote`, `github.read-pull-requests`, `github.place-review-comments`.
- **Extension**: the engine's `read/github.read-review-comments` (since 1.21), asked by
  `RepositorySession.readReviewComments` when a tab of a commit shows its changes and the branch checked out has a
  pull request among those read (`reads.reviewComments` in `src/engine/reads.ts`), with the token of VS Code's
  sign-in asked without asking the user.

Rules of the result:

- A thread has its file, its side (the old one for `LEFT`, the new one otherwise), the number of its line (`line`,
  or `originalLine` for a thread GitHub has no line for any more), the text of that line (the last line of the
  `diffHunk`, without its first character), whether it is resolved, whether it is outdated, and its comments in
  order, each with the login of its author (**ghost** when GitHub has none), its text, its date and its address.
- A thread with no comment, no line or no file is left out.
- The dates are read from `2026-11-30T10:15:00Z` as seconds since 1970.
- The errors are those of `github.read-pull-requests`.

When it runs, in Gitardo Desktop: when a Diff page or the page of a commit is shown, the branch checked out has an
open pull request among those read (`github.read-pull-requests`, by the name its upstream has on the main remote),
and the threads of that pull request were not read yet or the read is 120 seconds old; one request at a time. An
error is kept quiet, with a warning line in the Command log, "Could not read the review comments. `<what GitHub
said>`". The threads are forgotten when the pull request of the branch checked out is another, or none.

Acceptance:

- [ ] A recorded answer with a thread of two comments on line 12 of the new side of `src/parser.rs` gives its file,
      side, line, the text of the line from the hunk, both comments with their authors and dates, and the commits
      of the pull request.
- [ ] A thread with `line` null and `originalLine` 7 is at line 7 and outdated; a thread `LEFT` is on the old side;
      a resolved one is resolved.
- [ ] The request is one `POST` to `api.github.com` with the number of the pull request among its variables and the
      token in a header only.
- [ ] An answer with `errors` gives the message of the first.
- [ ] Extension: `read/github.read-review-comments` asks the host for the token of `github.com` with `ask` false,
      and with none answers `noToken` and sends nothing.

### `github.place-review-comments` — The lines the review comments are on

Says, for a file as a page shows it, which threads are on which of its lines.

- **Kind**: Derivation
- **Function**: `model::github::place_review_comments(input: &CommentPlaces) -> Vec<PlacedThread>`
- **Uses**: `github.read-review-comments`; by `github.review-comments`.
- **Extension**: `placeReviewComments` in `src/shared/reviewComments.ts`, the same rules in TypeScript, for the
  lines of the diffs of the tab of a commit.

Rules:

- A page is about the pull request when one of its two versions is the working tree, the index or what is checked
  out, or a commit of the pull request. Any other page has no thread.
- A thread of the new side is on the line of the new version of its file that has its number, and one of the old
  side on that line of the old version, when the text of that line is the text the comment was written on, compared
  without the spaces and the carriage return at its end.
- The file is the one of its path in the version of its side: the new path of a renamed file for the new side, the
  old one for the old side.
- A line that is not shown, or whose text differs, has no thread; several threads may be on one line, in the order
  GitHub gave.

Acceptance:

- [ ] A thread on line 12 of the new side is placed on line 12 of the new version when the line has its text, and
      nowhere when the line has another text.
- [ ] A thread of the old side is placed on the old version, never on the new one.
- [ ] In a renamed file, a thread of the new side is found by the new path and one of the old side by the old path.
- [ ] A page between two commits that are not of the pull request has no thread, even on a line with the same text.
- [ ] A line that ends with a carriage return is the line of a comment written on it without one.

### `github.review-comments` — The review comments on the lines

A line a reviewer commented on, in the pull request of the branch checked out, has a mark that says what was written.

- **Kind**: View
- **Function**: `views::github::review_comments_view(state: &ReviewMarks, ui) -> Vec<Intent>`
- **Entry points**: the Diff page (`diff.page`), on both sides; the lines of the diffs of the page of a commit
  (`commit-page.view`).
- **Reads**: `github.read-review-comments`.
- **Uses**: `github.read-review-comments`, `github.place-review-comments`, `diff.page`, `commit-page.view`.
- **Extension**: `ReviewMark` of `src/webview/ReviewComments.tsx`, beside the numbers of the lines of the diffs of
  the tab of a commit (`FileChanges.tsx`), with the same hint and the same click. The diff editor of VS Code, which
  is the Diff page of the extension, has none (Q1850).

- Beside the number of a line a thread is on (`github.place-review-comments`), a small speech bubble, in the accent
  color; muted when every thread of the line is resolved.
- Its hint says each thread of the line: **Resolved** or **Outdated** when it is, then each comment as
  `<author> · <date>` and its text under it, in plain text, the first 12 lines of each comment; then **Click to
  open it on GitHub**.
- A click opens the first thread of the line on GitHub, at its first comment, in the browser. Nothing else can be
  done to a thread here.
- The mark is drawn over the row and moves nothing: the rows keep their height.

Acceptance:

- [ ] With the branch of pull request #3 checked out, the Diff page of a file of the working tree has the mark on
      the line a thread is on, and its hint says the author and the text of the comment.
- [ ] The page of a commit of the pull request has the mark on the line of its diff, and the page of a commit that
      is not of it has none.
- [ ] A click on the mark opens the address of the thread.
- [ ] No request for the review comments is sent while no Diff page and no page of a commit is shown, nor when the
      branch checked out has no pull request.
- [ ] A resolved thread says **Resolved** in the hint, and its mark is muted.
- [ ] The mark matches its snapshots in each theme.
- [ ] Extension: the tab of a commit of the pull request has the mark on the line, with the hint of the thread; a
      click opens it.

### `hosting.read-pipelines` — Read the pipelines of commits on GitLab

What `github.read-commit-checks` gives for GitHub, on a GitLab: the pipeline of each commit asked and its jobs by
name, for the same mark and the same lines (`github.check-mark`, `github.checks-in-details`).

- **Kind**: Read
- **Function**: `engine::hosting::read_pipelines(http: &Http, request: &PipelinesRequest) -> Result<CommitChecks, HostingError>`
- **Reads**: one `POST https://<host>/api/graphql`, as `hosting.read-merge-requests` sends it, asking of
  `project(fullPath: $path)`, for each of the first 20 commits, `c<i>: pipelines(sha: "<hash>", first: 1) { nodes {
  status jobs(first: 50) { nodes { name status webPath } } } }`.
- **Uses**: `hosting.token`, `hosting.detect-remote`, `hosting.read-merge-requests`, `github.checks-to-ask`.

Rules of the result: the state of a commit is that of its newest pipeline, as `hosting.read-merge-requests` reads
it; a job is **passed** for `SUCCESS`, **failed** for `FAILED`, **skipped** for `SKIPPED`, `MANUAL` and `CANCELED`,
**running** for the other states; its page is `https://<host><webPath>`. A commit with no pipeline has none.

Acceptance:

- [ ] A recorded answer with a commit whose pipeline failed in the job `test` gives failed, with `build` passed and
      `test` failed by name.
- [ ] A commit with no pipeline has none.
- [ ] No request goes to any host name but that of the main remote.

### `hosting.read-discussions` — Read the discussions of a merge request on GitLab

What `github.read-review-comments` gives for GitHub, on a GitLab: the discussions of the merge request of the branch
checked out that are about a line, for the same marks (`github.review-comments`).

- **Kind**: Read
- **Function**: `engine::hosting::read_discussions(http: &Http, request: &DiscussionsRequest) -> Result<ReviewComments, HostingError>`
- **Reads**: one `POST https://<host>/api/graphql`, asking of `project(fullPath: $path) { mergeRequest(iid: $iid) }`
  for `commits(first: 100) { nodes { sha } }` and `discussions(first: 100)`, and of each its `resolved` and its
  first 30 `notes`, each with `author { username }`, `body`, `createdAt`, `url` and `position { filePath oldPath
  newLine oldLine diffRefs { headSha baseSha } }`. The text of the line, which GitLab does not give, is read from
  the commit of the position with `git show <commit>:<path>` when the repository has it (Q1851).
- **Uses**: `hosting.token`, `hosting.detect-remote`, `hosting.read-merge-requests`, `github.place-review-comments`.

Rules of the result: a discussion whose first note has a position is a thread, on the new side at `newLine`, or on
the old side at `oldLine` when it has no `newLine`; one with no position, a comment on the whole merge request, is
left out; a thread whose line cannot be read from the repository is left out.

Acceptance:

- [ ] A recorded answer with a discussion on line 12 of the new side and one on the whole merge request gives one
      thread, with its notes.
- [ ] A discussion on a removed line is on the old side.
- [ ] A position whose commit is not in the repository gives no thread.
