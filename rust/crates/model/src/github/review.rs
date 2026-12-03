//! The review comments of a pull request (`github.read-review-comments`), in threads, each about a line of a file;
//! and which threads are on which lines of a file as a page shows it (`github.place-review-comments`).

use crate::{CommitId, Timestamp};

/// The side of a diff a thread is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThreadSide {
    /// The version before: a line the pull request removes.
    Old,
    /// The version after: a line the pull request adds, or leaves as it was.
    New,
}

/// A comment of a thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewComment {
    /// The login of who wrote it; `ghost` when GitHub has none.
    pub author: String,
    /// Its text, as written.
    pub body: String,
    /// When it was written.
    pub created_at: Timestamp,
    /// Its address on GitHub.
    pub url: String,
}

/// A thread of review comments: the first comment on a line, and the replies to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewThread {
    /// The file it is about, from the top of the repository, with `/`.
    pub path: String,
    /// The side of the diff its line is on.
    pub side: ThreadSide,
    /// The number of its line in the file of its side, from 1.
    pub line: usize,
    /// The text of that line when the comment was written.
    pub line_text: String,
    /// Whether it is resolved.
    pub is_resolved: bool,
    /// Whether GitHub says the line changed since.
    pub is_outdated: bool,
    /// Its comments, in order; never empty.
    pub comments: Vec<ReviewComment>,
}

/// The threads of review comments of a pull request, with its commits.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReviewComments {
    /// The commits of the pull request.
    pub commits: Vec<CommitId>,
    /// The threads, in the order GitHub gave.
    pub threads: Vec<ReviewThread>,
}

/// A version of a file a page shows, as the places of the threads need to know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShownVersion<'a> {
    /// The working tree, the index or what is checked out: the branch the pull request is of.
    Live,
    /// A commit.
    Commit(&'a CommitId),
    /// Anything else: no version, or one that is no commit.
    Other,
}

/// A file as a page shows it, and the threads of the pull request of the branch checked out.
#[derive(Clone, Copy)]
pub struct CommentPlaces<'a> {
    /// The threads.
    pub review: &'a ReviewComments,
    /// The versions the page compares: the old one, then the new one.
    pub versions: (ShownVersion<'a>, ShownVersion<'a>),
    /// The path of the file in the old version, then in the new one, which differ for a renamed file.
    pub paths: (&'a str, &'a str),
    /// The text of the line of a side that has a number, from 1; none when the page does not show that line.
    pub line_text: &'a dyn Fn(ThreadSide, usize) -> Option<&'a str>,
}

/// A thread on a line of a file shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedThread {
    /// The thread, by its place among those read.
    pub thread: usize,
    /// The side of its line.
    pub side: ThreadSide,
    /// The number of its line on that side, from 1.
    pub line: usize,
}

/// The threads that are on the lines of a file as a page shows it: none unless the page shows the working tree, the
/// index, what is checked out or a commit of the pull request; then each thread of the file on the line of its side
/// that has its number, when that line has the text the comment was written on, compared without the spaces and the
/// carriage return at its end.
///
/// Feature: github.place-review-comments
#[must_use]
pub fn place_review_comments(input: &CommentPlaces<'_>) -> Vec<PlacedThread> {
    let is_about = |version: ShownVersion<'_>| match version {
        ShownVersion::Live => true,
        ShownVersion::Commit(commit) => input.review.commits.contains(commit),
        ShownVersion::Other => false,
    };
    if !is_about(input.versions.0) && !is_about(input.versions.1) {
        return Vec::new();
    }
    let mut placed = Vec::new();
    for (place, thread) in input.review.threads.iter().enumerate() {
        let path = match thread.side {
            ThreadSide::Old => input.paths.0,
            ThreadSide::New => input.paths.1,
        };
        if thread.path != path {
            continue;
        }
        let shown = (input.line_text)(thread.side, thread.line);
        if shown.is_some_and(|text| text.trim_end() == thread.line_text.trim_end()) {
            placed.push(PlacedThread {
                thread: place,
                side: thread.side,
                line: thread.line,
            });
        }
    }
    placed
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests {
    use super::{
        CommentPlaces, PlacedThread, ReviewComment, ReviewComments, ReviewThread, ShownVersion, ThreadSide,
        place_review_comments,
    };
    use crate::{CommitId, Timestamp};

    fn commit(digit: char) -> CommitId {
        CommitId::parse(&digit.to_string().repeat(40)).unwrap()
    }

    fn thread(path: &str, side: ThreadSide, line: usize, text: &str) -> ReviewThread {
        ReviewThread {
            path: path.to_owned(),
            side,
            line,
            line_text: text.to_owned(),
            is_resolved: false,
            is_outdated: false,
            comments: vec![ReviewComment {
                author: String::from("ada"),
                body: String::from("Why?"),
                created_at: Timestamp(0),
                url: String::from("https://github.com/owner/app/pull/3#discussion_r1"),
            }],
        }
    }

    /// The pull request of commit `a`, with some threads.
    fn review(threads: Vec<ReviewThread>) -> ReviewComments {
        ReviewComments {
            commits: vec![commit('a')],
            threads,
        }
    }

    /// The places of the threads in a file of the working tree against `HEAD`, whose sides have these lines.
    fn placed_in(review: &ReviewComments, paths: (&str, &str), sides: (&[&str], &[&str])) -> Vec<PlacedThread> {
        let line_text = |side: ThreadSide, line: usize| {
            let lines = match side {
                ThreadSide::Old => sides.0,
                ThreadSide::New => sides.1,
            };
            line.checked_sub(1).and_then(|index| lines.get(index)).copied()
        };
        place_review_comments(&CommentPlaces {
            review,
            versions: (ShownVersion::Live, ShownVersion::Live),
            paths,
            line_text: &line_text,
        })
    }

    #[test]
    fn github_place_review_comments__on_its_line_when_the_line_has_its_text_and_nowhere_when_it_has_another() {
        let review = review(vec![thread("src/a.rs", ThreadSide::New, 2, "    let b = 2;")]);
        let paths = ("src/a.rs", "src/a.rs");
        let same = placed_in(&review, paths, (&[], &["fn a() {", "    let b = 2;", "}"]));
        let expected = PlacedThread {
            thread: 0,
            side: ThreadSide::New,
            line: 2,
        };
        assert_eq!(same, [expected]);
        let moved = placed_in(&review, paths, (&[], &["fn a() {", "", "    let b = 2;", "}"]));
        assert_eq!(moved, []);
        let cut = placed_in(&review, paths, (&[], &["fn a() {"]));
        assert_eq!(cut, [], "a line that is not shown has no thread");
        let other = placed_in(
            &review,
            ("src/b.rs", "src/b.rs"),
            (&[], &["fn a() {", "    let b = 2;"]),
        );
        assert_eq!(other, [], "another file has no thread");
    }

    #[test]
    fn github_place_review_comments__a_thread_of_the_old_side_is_on_the_old_version_never_on_the_new_one() {
        let review = review(vec![thread("a.rs", ThreadSide::Old, 1, "old();")]);
        let on_old = placed_in(&review, ("a.rs", "a.rs"), (&["old();"], &["new();"]));
        assert_eq!(on_old.len(), 1);
        assert_eq!((on_old[0].side, on_old[0].line), (ThreadSide::Old, 1));
        let only_new = placed_in(&review, ("a.rs", "a.rs"), (&["other();"], &["old();"]));
        assert_eq!(only_new, []);
    }

    #[test]
    fn github_place_review_comments__in_a_renamed_file_each_side_is_found_by_its_own_path() {
        let review = review(vec![
            thread("new.rs", ThreadSide::New, 1, "kept();"),
            thread("old.rs", ThreadSide::Old, 1, "kept();"),
            thread("old.rs", ThreadSide::New, 1, "kept();"),
        ]);
        let placed = placed_in(&review, ("old.rs", "new.rs"), (&["kept();"], &["kept();"]));
        let found: Vec<(usize, ThreadSide)> = placed.iter().map(|placed| (placed.thread, placed.side)).collect();
        assert_eq!(found, [(0, ThreadSide::New), (1, ThreadSide::Old)]);
    }

    #[test]
    fn github_place_review_comments__a_page_between_commits_that_are_not_of_the_pull_request_has_no_thread() {
        let review = review(vec![thread("a.rs", ThreadSide::New, 1, "same();")]);
        let line_text = |_: ThreadSide, _: usize| Some("same();");
        let (of_it, before, unrelated) = (commit('a'), commit('b'), commit('c'));
        let places = |versions| {
            place_review_comments(&CommentPlaces {
                review: &review,
                versions,
                paths: ("a.rs", "a.rs"),
                line_text: &line_text,
            })
        };
        let none = places((ShownVersion::Commit(&before), ShownVersion::Commit(&unrelated)));
        assert_eq!(none, []);
        assert_eq!(places((ShownVersion::Other, ShownVersion::Other)), []);
        let commit_of_it = places((ShownVersion::Commit(&before), ShownVersion::Commit(&of_it)));
        assert_eq!(commit_of_it.len(), 1);
        assert_eq!(places((ShownVersion::Commit(&before), ShownVersion::Live)).len(), 1);
    }

    #[test]
    fn github_place_review_comments__a_line_that_ends_with_a_carriage_return_is_the_line_of_the_comment() {
        let review = review(vec![
            thread("a.rs", ThreadSide::New, 1, "call();"),
            thread("a.rs", ThreadSide::New, 1, "call();  "),
        ]);
        let placed = placed_in(&review, ("a.rs", "a.rs"), (&[], &["call();\r"]));
        let threads: Vec<usize> = placed.iter().map(|placed| placed.thread).collect();
        assert_eq!(threads, [0, 1], "several threads may be on one line, in order");
    }
}
