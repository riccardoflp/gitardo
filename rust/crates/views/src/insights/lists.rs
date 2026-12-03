//! The lists of the Insights page: the files changed most often and the people, each row with a bar as long as its
//! commits against the row with most, its commits, and the lines added and removed. A click on a file shows its
//! history in the timeline, a click on a person the commits by that author.

use model::contract::FeatureId;
use model::insights::{FileNumbers, Lines, Numbers, PersonNumbers};
use ui::layout::{Align, Area, place};
use ui::{AccessRole, Description, Label, MenuEntry, Rect, Response, Sense, TextKind, Tone, Ui};

use super::{InsightsIntent, InsightsPath};
use crate::file_view::{FileTarget, FileViewIntent};
use crate::files::FilesPageIntent;
use crate::icons;
use crate::intent::Intent;
use crate::number::float_of_count;
use crate::text::insights as words;

/// The width of the column of the bars.
const BAR_WIDTH: f32 = 160.0;
/// The width of the column of the commits.
const COMMITS_WIDTH: f32 = 110.0;
/// The width of the column of the lines.
const LINES_WIDTH: f32 = 170.0;

/// The choices of the menu of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileChoice {
    /// **Show file history**.
    History,
    /// **Insights of this file**.
    Insights,
    /// **Open file**.
    Open,
}

/// The choices of the menu of a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PersonChoice {
    /// **Show their commits**.
    Commits,
    /// **Copy the email**.
    CopyEmail,
}

/// The numbers at the right of a row.
#[derive(Clone, Copy)]
struct Counts {
    /// Its commits.
    commits: u32,
    /// The commits of the first row of its list, which the bar is measured against.
    most: u32,
    /// Its lines; none for a binary file.
    lines: Option<Lines>,
}

/// The row under the pointer and the keyboard: a list item with a name, lit while the pointer is on it.
fn row(ui: &mut Ui<'_>, rect: Rect, (key, index, name): (&str, usize, &str)) -> Response {
    let id = ui.id((key, index));
    let response = ui.interact(id, rect, Sense::CLICK | Sense::HOVER);
    ui.describe(id, rect, &Description::new(AccessRole::ListItem, name));
    if response.contains_pointer {
        let theme = *ui.theme();
        ui.fill_rounded_rect(rect, theme.sizes.radius.small, theme.colors.list_hover);
    }
    response
}

/// The lines, the commits and the bar of a row, from the right.
fn counts(ui: &mut Ui<'_>, parts: &mut Area, counts: Counts) {
    let lines = counts.lines.map_or_else(|| String::from(words::BINARY), words::lines);
    let label = Label::new(&lines).tone(Tone::Muted).align(Align::End);
    let _ = ui.label(parts.right(LINES_WIDTH), &label);
    let commits = words::commits(counts.commits);
    let _ = ui.label(parts.right(COMMITS_WIDTH), &Label::new(&commits).align(Align::End));
    let theme = *ui.theme();
    let thickness = theme.sizes.spacing.small;
    let track = place(
        parts.right(BAR_WIDTH),
        (BAR_WIDTH, thickness),
        (Align::Start, Align::Center),
    );
    let length = |count: u32| float_of_count(usize::try_from(count).unwrap_or(usize::MAX));
    let part = length(counts.commits) / length(counts.most.max(1));
    ui.fill_rounded_rect(track, thickness * 0.5, theme.colors.border);
    let filled = Rect::new(track.x, track.y, (track.width * part).max(thickness), track.height);
    ui.fill_rounded_rect(filled, thickness * 0.5, theme.colors.accent);
}

/// A file: its icon and its path, then its bar, its commits and its lines. A click shows its history in the
/// timeline; its menu has **Show file history**, **Insights of this file** and **Open file**.
pub(super) fn file_row(
    ui: &mut Ui<'_>,
    rect: Rect,
    (index, file): (usize, &FileNumbers),
    numbers: &Numbers,
) -> Vec<Intent> {
    let response = row(ui, rect, ("insights file", index, &file.path));
    let mut parts = Area::with_gap(rect, ui.theme().sizes.spacing.large);
    let most = numbers.files.first().map_or(1, |first| first.commits);
    counts(
        ui,
        &mut parts,
        Counts {
            commits: file.commits,
            most,
            lines: file.lines,
        },
    );
    let side = ui.theme().sizes.icon;
    let last = file.path.rsplit('/').next().unwrap_or_default();
    ui.file_icon_in(parts.left(side), ui::FileOrFolder::File(last), Tone::Muted);
    let _ = ui.label(parts.rest(), &Label::new(&file.path));
    let entries = [
        MenuEntry::Item(icons::action(
            icons::HISTORY,
            words::SHOW_FILE_HISTORY,
            FileChoice::History,
        )),
        MenuEntry::Item(icons::without_icon(words::OF_THIS_FILE, FileChoice::Insights)),
        MenuEntry::Separator,
        MenuEntry::Item(icons::action(icons::OPEN_FILE, words::OPEN_FILE, FileChoice::Open)),
    ];
    let chosen = ui.context_menu(("insights file menu", index), &response, &entries);
    let history = || {
        let feature = FeatureId("file-history.file");
        Intent::Files(FilesPageIntent::Run(feature, file.path.clone()))
    };
    match chosen {
        Some(FileChoice::History) => vec![history()],
        Some(FileChoice::Insights) => vec![Intent::Insights(InsightsIntent::OpenPath(InsightsPath {
            path: file.path.clone(),
            is_folder: false,
        }))],
        Some(FileChoice::Open) => vec![Intent::FileView(FileViewIntent::Open(FileTarget::working_tree(
            &file.path,
        )))],
        None if response.clicked => vec![history()],
        None => Vec::new(),
    }
}

/// A person: their name, then their bar, their commits and their lines; the pointer on the row says the email. A
/// click narrows the timeline to their commits; their menu has **Show their commits** and **Copy the email**.
pub(super) fn person_row(
    ui: &mut Ui<'_>,
    rect: Rect,
    (index, person): (usize, &PersonNumbers),
    numbers: &Numbers,
) -> Vec<Intent> {
    let response = row(ui, rect, ("insights person", index, &person.name));
    ui.tooltip(&response, &person.email);
    let mut parts = Area::with_gap(rect, ui.theme().sizes.spacing.large);
    let most = numbers.people.first().map_or(1, |first| first.commits);
    counts(
        ui,
        &mut parts,
        Counts {
            commits: person.commits,
            most,
            lines: Some(person.lines),
        },
    );
    let _ = ui.label(parts.rest(), &Label::new(&person.name).kind(TextKind::Body));
    let entries = [
        MenuEntry::Item(icons::action(
            icons::TIMELINE,
            words::SHOW_COMMITS,
            PersonChoice::Commits,
        )),
        MenuEntry::Item(icons::action(icons::COPY, words::COPY_EMAIL, PersonChoice::CopyEmail)),
    ];
    let show = || vec![Intent::Insights(InsightsIntent::ShowAuthor(person.name.clone()))];
    match ui.context_menu(("insights person menu", index), &response, &entries) {
        Some(PersonChoice::Commits) => show(),
        Some(PersonChoice::CopyEmail) => {
            ui.copy_to_clipboard(person.email.clone());
            Vec::new()
        }
        None if response.clicked => show(),
        None => Vec::new(),
    }
}
