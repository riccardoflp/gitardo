//! The words of the conflicts that are the same (`review.accept-same`) and of the keys of the review
//! (`review.keyboard`).

/// The note of a conflict that is the same as others: **Same as 2 others**.
#[must_use]
pub fn same_as(others: usize) -> String {
    if others == 1 {
        String::from("Same as 1 other")
    } else {
        format!("Same as {others} others")
    }
}

/// Where the conflicts that are the same as one of a file are: *In this file at line 40; in src/b.rs at line 12*.
#[must_use]
pub fn same_places(path: &str, places: &[(&str, usize)]) -> String {
    let said: Vec<String> = places
        .iter()
        .map(|(other, line)| {
            let file = if *other == path { "this file" } else { other };
            format!("in {file} at line {line}")
        })
        .collect();
    let said = said.join("; ");
    let mut letters = said.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// **Accept all 3**, on the card of a conflict that is the same as 2 others.
#[must_use]
pub fn accept_all_same(conflicts: usize) -> String {
    format!("Accept all {conflicts}")
}

/// Its tooltip.
#[must_use]
pub fn accept_all_same_tooltip(others: usize) -> String {
    let (them, all) = if others == 1 {
        (String::from("the 1 that is the same"), "both")
    } else {
        (format!("the {others} that are the same"), "them")
    };
    format!("Put this resolution in place of this conflict and of {them}, and accept {all} (Shift+Alt+A)")
}
