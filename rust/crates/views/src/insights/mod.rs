//! The Insights page (`insights.page`): the numbers of a history over a span of time, counted from one `git log
//! --numstat` as it prints (D103). A head with the branch, the path and the span; the commits of each week as bars;
//! the files changed most often and the people, each with a bar of its commits and its lines; rows one under the
//! other in a scroll area, those in sight drawn, with the rectangles and the text of the other pages.

mod head;
mod lists;
mod weeks;

use model::insights::{Numbers, Span};
use model::state::{Branch, RemoteBranch};
use ui::layout::{Insets, inset};
use ui::{AccessRole, Label, Rect, TextKind, Tone, Ui};

use crate::intent::Intent;
use crate::text::insights as words;

/// The widest the page is drawn.
const PAGE_WIDTH: f32 = 960.0;
/// How many rows high the bars of the weeks are.
const BARS_ROWS: f32 = 4.0;

/// A folder or a file whose changes alone are counted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InsightsPath {
    /// Its path from the top of the repository, with `/`.
    pub path: String,
    /// Whether it is a folder.
    pub is_folder: bool,
}

/// What the page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InsightsPageState<'a> {
    /// The name of the repository.
    pub repository: &'a str,
    /// The branch whose history is counted, by its full name; none for what is checked out.
    pub branch: Option<&'a str>,
    /// The local branches, which the head offers.
    pub local: &'a [Branch],
    /// The remote branches, which the head offers.
    pub remote: &'a [RemoteBranch],
    /// The folder or the file whose changes alone are counted; none for the whole repository.
    pub path: Option<&'a InsightsPath>,
    /// How far back the numbers go.
    pub span: Span,
    /// The numbers so far; none before the first ones came.
    pub numbers: Option<&'a Numbers>,
    /// Whether git still prints.
    pub is_reading: bool,
    /// What git said when the read failed.
    pub failed: Option<&'a str>,
}

/// Something asked of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InsightsIntent {
    /// Open the page for the repository shown: all of it, what is checked out.
    Open,
    /// **Insights…** of the menu of the row of a repository: show it, then open the page.
    OpenForTab(usize),
    /// Open the page for a folder or a file of the repository shown.
    OpenPath(InsightsPath),
    /// A span chosen.
    Span(Span),
    /// A branch chosen, by its full name; none for what is checked out.
    Branch(Option<String>),
    /// **Whole repository**: every file again.
    WholeRepository,
    /// **Refresh**: read the history and count again.
    Refresh,
    /// A person clicked: the timeline narrowed to the commits by that author, as a list.
    ShowAuthor(String),
}

/// A row of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    /// What the numbers are of, the span and **Refresh**.
    Head,
    /// The line of the totals, or what is said in their place.
    Summary,
    /// That the history has more commits than were counted.
    Capped,
    /// A row left empty between two parts.
    Gap,
    /// A title: of the weeks, of the files or of the people.
    Title(Part),
    /// The bars of the weeks.
    Weeks,
    /// The dates of the first and of the last week.
    Axis,
    /// A file, by its place.
    File(usize),
    /// A person, by their place.
    Person(usize),
}

/// A part of the page with a title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// **Commits by week**.
    Weeks,
    /// **Files changed most often**.
    Files,
    /// **People**.
    People,
}

/// The Insights page.
///
/// Feature: insights.page
pub fn page(state: &InsightsPageState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let clip = ui.current_clip();
    let sizes = ui.theme().sizes;
    let area = inset(
        Rect::new(clip.x, clip.y, PAGE_WIDTH.min(clip.width), clip.height),
        Insets::all(sizes.spacing.large + sizes.spacing.small),
    );
    let rows = rows(state);
    let line = sizes.control_height + sizes.spacing.small;
    let height = |row: &Row| if *row == Row::Weeks { line * BARS_ROWS } else { line };
    let content = (area.width, rows.iter().map(height).sum());
    let mut intents = Vec::new();
    ui.region("insights", (area, AccessRole::Region, words::PAGE), |ui| {
        let (_, drawn) = ui.scroll_area("insights rows", area, content, |ui, inside| {
            let mut intents = Vec::new();
            let gutter = ui.theme().sizes.spacing.large * 1.5;
            let mut top = inside.y;
            for row in &rows {
                let rect = Rect::new(inside.x, top, (inside.width - gutter).max(0.0), height(row));
                top = rect.bottom();
                if rect.bottom() >= area.y && rect.y <= area.bottom() {
                    intents.extend(draw_row(state, *row, ui, rect));
                }
            }
            intents
        });
        intents = drawn;
    });
    intents
}

/// The rows of the page, in order: the head and the line of the totals, then, once there are commits, the weeks, the
/// files, which a page of one file leaves out, and the people.
fn rows(state: &InsightsPageState<'_>) -> Vec<Row> {
    let mut rows = vec![Row::Head, Row::Summary];
    let Some(numbers) = state.numbers.filter(|numbers| numbers.commits > 0) else {
        return rows;
    };
    if numbers.is_capped {
        rows.push(Row::Capped);
    }
    rows.extend([Row::Gap, Row::Title(Part::Weeks), Row::Weeks, Row::Axis]);
    let is_one_file = state.path.is_some_and(|path| !path.is_folder);
    if !is_one_file && !numbers.files.is_empty() {
        rows.extend([Row::Gap, Row::Title(Part::Files)]);
        rows.extend((0..numbers.files.len()).map(Row::File));
    }
    rows.extend([Row::Gap, Row::Title(Part::People)]);
    rows.extend((0..numbers.people.len()).map(Row::Person));
    rows
}

/// One row.
fn draw_row(state: &InsightsPageState<'_>, row: Row, ui: &mut Ui<'_>, rect: Rect) -> Vec<Intent> {
    let numbers = state.numbers;
    match row {
        Row::Head => head::head(state, ui, rect),
        Row::Summary => {
            summary(state, ui, rect);
            Vec::new()
        }
        Row::Capped => {
            let _ = ui.label(rect, &Label::new(words::CAPPED).tone(Tone::Warning));
            Vec::new()
        }
        Row::Title(part) => {
            title(numbers, part, ui, rect);
            Vec::new()
        }
        Row::Weeks => {
            weeks::bars(ui, rect, numbers.map_or(&[], |numbers| numbers.weeks.as_slice()));
            Vec::new()
        }
        Row::Axis => {
            weeks::axis(ui, rect, numbers.map_or(&[], |numbers| numbers.weeks.as_slice()));
            Vec::new()
        }
        Row::File(index) => numbers
            .and_then(|numbers| Some(lists::file_row(ui, rect, (index, numbers.files.get(index)?), numbers)))
            .unwrap_or_default(),
        Row::Person(index) => numbers
            .and_then(|numbers| {
                Some(lists::person_row(
                    ui,
                    rect,
                    (index, numbers.people.get(index)?),
                    numbers,
                ))
            })
            .unwrap_or_default(),
        Row::Gap => Vec::new(),
    }
}

/// The line under the head: what git said when the read failed; **Reading…** before the first numbers; the totals,
/// after **Reading…** while git still prints; or that the span has no commit.
fn summary(state: &InsightsPageState<'_>, ui: &mut Ui<'_>, rect: Rect) {
    if let Some(failed) = state.failed {
        let _ = ui.label(rect, &Label::new(failed).tone(Tone::Error));
        return;
    }
    let said = match state.numbers {
        Some(numbers) if numbers.commits > 0 && state.is_reading => {
            format!("{} {}", words::READING, words::summary(numbers))
        }
        Some(numbers) if numbers.commits > 0 => words::summary(numbers),
        _ if state.is_reading => String::from(words::READING),
        _ => String::from(words::NO_COMMITS),
    };
    let _ = ui.label(rect, &Label::new(&said).tone(Tone::Muted));
}

/// The title of a part, with how many files or people there are in all when more than those listed.
fn title(numbers: Option<&Numbers>, part: Part, ui: &mut Ui<'_>, rect: Rect) {
    let (name, more) = match (part, numbers) {
        (Part::Weeks, _) => (words::WEEKS, None),
        (Part::Files, Some(numbers)) if numbers.files_count > numbers.files.len() => (
            words::FILES,
            Some(words::files_listed(numbers.files.len(), numbers.files_count)),
        ),
        (Part::Files, _) => (words::FILES, None),
        (Part::People, Some(numbers)) if numbers.people_count > numbers.people.len() => (
            words::PEOPLE,
            Some(words::people_listed(numbers.people.len(), numbers.people_count)),
        ),
        (Part::People, _) => (words::PEOPLE, None),
    };
    let gap = ui.theme().sizes.spacing.medium;
    let width = ui.label(rect, &Label::new(name).kind(TextKind::Strong));
    if let Some(more) = more {
        let after = Rect::new(
            rect.x + width + gap,
            rect.y,
            (rect.width - width - gap).max(0.0),
            rect.height,
        );
        let _ = ui.label(after, &Label::new(&more).tone(Tone::Muted));
    }
}
