# Insights

The numbers of a repository over a span of time: which files change most often, who changed them and how much, and how
many commits each week had, for the history of what is checked out, of a branch, or of one folder or file of it, on
the **Insights** page
([D103](../08-decisions.md#d103--the-numbers-of-a-repository-counted-from-one-git-log-as-it-prints-on-a-page-of-their-own-proposed)).
Everything is counted on this computer from one `git log --numstat`, as git prints it; nothing is sent anywhere, and
nothing is kept once the page is closed.

### `insights.read-numbers` — What the commits of a span changed, counted as git prints them

The commits of a history over a span of time, each with who made it, when, and the lines it added and removed in each
file, read by one `git log --numstat` as it prints and counted as it goes: the numbers so far are given every few
hundred commits, so that the page shows them while git still reads.

- **Kind**: Read
- **Function**: `git::read::insights::read_numbers(git: &Git, request: &NumbersRequest, numbers: &mut dyn FnMut(Numbers)) -> Result<Numbers, GitError>`
- **Reads**:
  - `git log -z --numstat -M --no-ext-diff --no-textconv --no-color --format=%x01%ct%x00%aN%x00%aE
    --max-count=100001 [--since=@<seconds>] <revision> -- [:(literal)<path>]`: one record for each commit, started
    by the byte 1, with the time it was committed, and the name and the email of its author as `.mailmap` gives
    them (`%aN`, `%aE`), which are those of the commit when the repository has no `.mailmap`; then one entry
    for each file it changed, `<added>\t<removed>\t<path>`, or `<added>\t<removed>\t` followed by the path before and
    the path after for a file git found renamed, each ended by a NUL; `-\t-\t` for a file git takes as binary, which
    has no lines.
  - The revision is `HEAD`, or the full name of the branch asked for (`refs/heads/<name>`, `refs/remotes/<name>`).
    In a repository with no commit yet, nothing is run and the numbers are all zero.
  - `--since` is left out for the whole history. It is the time of the commit, as `git log --since` reads it, and the
    weeks are those of the same time (Q1877).
  - One commit more than the 100,000 it counts at most is asked for, which says whether the history of the span has
    more.
- **Uses**: `insights.count`, `insights.week-bars`; by `insights.page`.
- **Extension**: `read/insights.read-numbers` (protocol 1.24): `{ revision, span, path }` beside `repository`; the
  numbers so far come in the notification `read/insights.numbers`, `{ read, numbers }`, and the request is answered
  with the last ones when git ends. `$/cancel` stops git. Answered by the engine (`server::reads::insights`), the
  span counted back from the engine's clock. Built: `insightsNumbers` of `src/engine/insights.ts` asks it with a
  signal whose abort sends `$/cancel`, and hands the notifications of its request to whoever asked.

- The read is `git log` as the timeline reads it ([D54](../08-decisions.md#d54--the-timeline-is-read-by-one-git-log-as-it-prints)):
  what git prints is taken a part at a time, the commits whose record is whole are counted, and the numbers are given
  after the first part and then each time 200 more commits were counted, and once more when git ends. Cancelled, git
  is killed and nothing more is given.
- A merge is one commit: git prints no file for it without `-m`, so the lines it brought are counted once, in the
  commits that wrote them.
- A file git found renamed in a commit is counted under its name after; the commits before, which git prints later,
  are counted under that name too, as far as the renames printed say (`insights.count`). No `--follow` and no second
  read: with a folder or a file asked for, the history is the one of that path, and what the file was called before
  is not looked for (Q1879).
- Past 100,000 commits the read stops, and the numbers say they are those of the newest 100,000 (`is_capped`).
- As built, the request (`NumbersRequest`) carries the moment the span starts at and the moment of now, which the
  caller reads from its clock, and the most commits to count, 100,000 for a page. The numbers given while git prints
  go to the function handed in, and the last ones are what the read returns. A commit on a branch that still changed
  a file under its old name, printed before the commit that renamed it, is counted under the old name, which is then
  listed beside the new one. Paths that are not UTF-8 are read with the bytes that are not replaced.

Acceptance:

- [x] Three commits of two authors over two files give 3 commits, 2 people and 2 files, each file with the commits
      that changed it and the lines added and removed, and git's output recorded for them parses to the same.
- [x] A commit that renamed `a.txt` to `b.txt` and changed a line of it, and the commit before that changed `a.txt`,
      count as two commits of `b.txt`, and `a.txt` is not listed.
- [x] A binary file changed is counted as a file changed in one commit, with no lines.
- [x] A merge of a branch with two commits is one commit more than they are, with no file, and the lines of the two
      commits are counted once.
- [x] With `.mailmap` giving `Ada <ada@example.com>` for the commits of `ada <ada@old.example>`, both count under
      Ada.
- [x] With a span of 30 days, a commit of 40 days ago is not counted; with a folder, only the commits that changed a
      file under it, and only those files.
- [x] A path with spaces and non-ASCII letters comes back as git has it.
- [x] Asked for at most 2 commits in a history of 3, it counts the 2 newest and says the numbers are capped.
- [x] Cancelled after the first numbers, it gives no more and ends as cancelled.
- [x] In a repository with no commit, it gives numbers of zero commits and runs no `git log`.

### `insights.count` — The numbers, from what the commits changed

Adds what some commits changed to what was counted before, and says the numbers a page shows: the totals, the files
changed most often, the people, and the commits of each week.

- **Kind**: Derivation
- **Function**: `model::insights::count(counted: &mut Counted, commits: &[CommitChanges])`, and
  `Counted::numbers(&self, shape: &NumbersShape) -> Numbers`
- **Uses**: `insights.week-bars`; by `insights.read-numbers`.
- **Extension**: built: counted by the engine, whose numbers the tab draws as they are sent.

Rules:

- **Totals**: the commits, the lines added and the lines removed, the files changed at least once, the people.
- **A file** has the commits that changed it, the lines they added to it and removed from it, and whether git took it
  as binary in every one of them, in which case it has no lines. The files are listed by the commits that changed
  them, most first; then by the lines added and removed together, most first; then by path. The first 100 are given,
  with how many there are in all.
- **A rename**: the commits come newest first. A commit that renamed `old` to `new` makes `old` another name of
  `new`, or of what `new` itself was renamed to later: what an older commit changed in `old` is counted in that file.
  What was counted under `old` before the rename was read, a newer file of the same name, stays where it is.
- **A person** is a name, as `.mailmap` gives it: two emails with one name are one person, as `git shortlog` counts
  them, and the email said is the one of their newest commit. A person has the commits they made and the lines those
  added and removed. The people are listed by commits, most first; then by lines; then by name. The first 100 are
  given, with how many there are in all.
- **A commit with no file**, a merge or an empty commit, is a commit of its author and of its week.
- **The weeks**: each commit is counted in the week it was committed in, Monday to Sunday, in UTC
  (`insights.week-bars`).
- Counting some commits and then some more gives what counting them all at once gives.

Acceptance:

- [x] Two commits of Ada changing `a.rs` (+3 −1, +2 −0) and one of Bob changing `a.rs` (+1 −1) and `b.rs` (+4 −0)
      give `a.rs` with 3 commits, +6 −2, before `b.rs` with 1 commit, +4 −0; Ada with 2 commits, +5 −1, before Bob
      with 1, +5 −1.
- [x] Files with the same commits are listed by lines changed, then by path.
- [x] A rename read after a newer change of the new name puts the older changes of the old name under the new one.
- [x] A file binary in every commit has no lines; one that was text in one of them has the lines of that one.
- [x] Two emails under one name are one person, with the email of the newest commit.
- [x] With 150 files, the numbers list 100 and say 150.
- [x] Counting in two halves gives the same numbers as counting at once.

### `insights.week-bars` — The commits of each week, as bars that fit

Turns the commits counted in each week into the bars the page draws, oldest first, with no week left out and never
more bars than fit.

- **Kind**: Derivation
- **Function**: `model::insights::week_bars(weeks: &BTreeMap<i64, u32>, between: &WeekRange) -> Vec<WeekBar>`
- **Uses**: by `insights.count`.
- **Extension**: built: the bars come with the numbers the engine sends; the tab says each as the page does
  (`weekText` of `src/shared/insights.ts`).

Rules:

- A week starts on Monday at 00:00 UTC. The bars go from the week the span starts in, or, for the whole history, the
  week of the oldest commit counted, to the week of now; a week with no commit is a bar of zero.
- At most 104 bars. With more weeks than that, each bar is as many weeks as it takes, the same for every bar but the
  newest, which has the weeks left: 300 weeks are 100 bars of 3 weeks.
- A bar says the Monday it starts on, how many weeks it is, and its commits.
- A commit dated after now, as a clock set wrong makes them, is counted in the newest bar; one dated before the span
  starts, in the oldest.

Acceptance:

- [x] Commits on a Sunday and on the Monday after are in two bars, the second starting that Monday.
- [x] A span of 30 days ending on a Wednesday gives 5 bars, the weeks with no commit at zero.
- [x] 300 weeks give 100 bars of 3 weeks, whose commits are the sum of their weeks.
- [x] 105 weeks give 53 bars, the newest of 1 week.
- [x] With no commit and the whole history asked for, there is one bar, of the week of now, at zero.

### `insights.page` — The Insights page

A page with the numbers of the history of what is checked out, of a branch, or of a folder or a file of it, over the
last 30 days, 90 days, year, or all of it: the commits by week, the files changed most often, and the people who
changed them, each with their commits and the lines added and removed.

- **Kind**: View
- **Function**: `views::insights::page(state: &InsightsPageState, ui: &mut Ui) -> Vec<Intent>`
- **Entry points**: **Insights…** in the context menu of the row of a repository in **Repositories** (`repo.tabs`);
  **Insights** in Quick search; **Insights** in the context menu of a folder or a file of the Files page, for that
  folder or file; **Insights of this file** in the menu of a file of the page itself.
- **Reads**: `insights.read-numbers`, on a worker, when the page opens, when the span, the branch or the path
  changes, and on **Refresh**; never because the repository was read again, since the numbers of a span do not change
  with a commit as a list of files does, and the read is not a short one.
- **Uses**: `insights.read-numbers`, `file-history.file`, `search.list-mode`, `file-view.page`, `ui.page-trail`.
- **Extension**: the **Insights** editor tab (`gitardo.insights`), one for each repository, opened by **Insights…**
  in the menu of the row of a repository of **Gitardo Repositories**, by **Gitardo: Insights** in the Command
  Palette, and by **Gitardo: Insights** in the context menu of a folder or a file of VS Code's Explorer, titled
  **Insights · `<repository>`**. It has the same head, bars and lists, read by the engine
  (`read/insights.read-numbers`) and shown as they come; closing the tab, or asking for another span, branch or path,
  cancels the read. A click on a file shows its history in the graph, on a person the commits of that author as a
  list, and **Open file** opens it in an editor. The tab keeps nothing across a reload of the window. Built:
  `InsightsTabs` in `src/extension/insights.ts`, which `ViewMessages` owns, `InsightsApp.tsx`, and what both use in
  `src/shared/insights.ts`; the bars are elements sized in CSS, in the color of the focus border. The branch is
  chosen from the menu the webviews draw. The tab of a repository open already is shown and counts the folder or the
  file asked for. A click on a person sets the filter **Author** of the graph to the name, with the graph in focus.
  The tab reads when it opens with the span of 90 days whatever the tab before had. Tested by
  `test/insights.test.ts`, "insights.page", by `test/engineInsights.test.ts`, "insights.read-numbers", and by
  `test/e2e/suite.ts`, step "counts the commits, the files and the people in the Insights tab".

- The page is titled **Insights** in its trail. Its head says what the numbers are of: the name of the repository;
  the branch, on a button that opens the list of the local and the remote branches, **What is checked out** first,
  which is what a page opened shows; and, for a folder or a file, its path, with **Whole repository**, which goes
  back to all of it. At the right of the head, the span, **30 days**, **90 days**, **Year** and **All**, the one
  chosen lit, **90 days** when the page opens; and **Refresh**.
- Under the head, one line: **`<n>` commits by `<n>` people · `<n>` files · +`<added>` −`<removed>`**, with
  **Reading…** before it while git still prints, the numbers growing as they come; **No commits in this span.** when
  there are none; what git said when the read failed. When the history of the span has more than 100,000 commits:
  **Only the newest 100,000 commits of this span are counted.**
- **Commits by week**: one bar for each week of the span, oldest at the left, as high as its commits against the
  week with most, drawn with the color of the accent; the pointer on a bar says **Week of `<date>`: `<n>` commits**,
  or **`<k>` weeks from `<date>`: `<n>` commits** when a bar is several weeks. Under the bars, the date of the first
  week at the left and of the last at the right.
- **Files changed most often**: for each file its path, a bar as long as its commits against the file with most, its
  commits, and **+`<added>` −`<removed>`**, or **binary** for a file with no lines; above them, when there are more
  than the 100 listed, **The 100 files changed most often of `<n>`**. A click on a file shows its history in the
  timeline (`file-history.file`); its menu has **Show file history**, **Insights of this file** and **Open file**. A
  page of one file leaves this list out.
- **People**: for each person the name, a bar as long as their commits against the person with most, their commits,
  and **+`<added>` −`<removed>`**; the pointer on a name says the email. A click on a person narrows the timeline to
  the commits by that author, as a list (`search.list-mode` with **Author** and the name); their menu has **Show
  their commits** and **Copy the email**.
- Changing the span, the branch or the path, **Refresh**, and closing the page stop the read running; a page opened
  again reads again. The page of another repository shown reads that repository. Nothing is kept once the page is
  closed, and nothing is sent anywhere: the numbers are counted on this computer from what git prints.
- The bars and the rows are drawn with what the window draws its other rows with: rectangles in the colors of the
  theme, and text. No library of charts.
- As built, the read runs on a worker of the window (`app::work::insights::read_insights`), which sends the numbers
  so far as they come and the last ones when git ends; the store keeps them with the page of each tab of a
  repository (`app::store::insights`), and the numbers of a read no longer wanted are left aside. The span chosen
  stays for the next opening while the window is open; the branch and the path do not. The button of the branch says
  **What is checked out** or the short name of the branch chosen, and its list is a menu, which scrolls when the
  branches are many. The span chosen is the button on the ground of buttons, the others are words alone. A week with
  no commit is a line of the color of borders. The entries **Insights…**, **Insights** and **Insights of this file**
  have no icon, since none of those drawn says numbers. A click on a person puts **Author** and the name in the
  search box and lists their commits (`git log --author` with the name, as the search does, which finds a name that
  holds it too); the funnel of the box stays as it was. The Activity tab says the read as **Counting what the
  commits changed**.

Acceptance:

- [x] In a repository with commits of two authors over two files, the page lists both files with their commits and
      lines, both people, and says the totals in its line.
- [x] **30 days** chosen on a Wednesday, with a commit of two days before and one of 40 days before that, counts
      one commit, and the bars are the 5 of the weeks the 30 days touch.
- [x] Choosing another span while a read runs cancels it and starts another; closing the page cancels the read, and
      numbers that come after are not shown.
- [x] A click on a file narrows the timeline to the history of that file; a click on a person shows the commits by
      that author as a list.
- [x] **Insights** on the folder `src` in the Files page opens the page of `src`, which lists only the files under
      it and the people who changed them; **Whole repository** goes back to all of it.
- [x] Choosing a branch in the head counts the history of that branch.
- [x] **Insights…** in the menu of the row of a repository opens the page, and Quick search has **Insights**.
- [x] The page matches its snapshots in the dark and the light theme, with numbers and with no commit in the span.
- [x] Extension: **Gitardo: Insights** opens the tab of the repository, which lists the files changed most often and
      the people, and a click on a file shows its history in the graph.
