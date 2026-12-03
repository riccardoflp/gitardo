//! What the banner of a bisect says, and how the marks of the commits look.

#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use model::CommitId;
use model::bisect::Bisect;
use model::graph::BisectMark;

use super::{BannerSays, BisectBanner, marks_view};

fn commit(digit: char) -> CommitId {
    CommitId::parse(&digit.to_string().repeat(40)).unwrap_or_else(|| panic!("no hash"))
}

fn says(bisect: &Bisect, head: char) -> BannerSays {
    let head = commit(head);
    BisectBanner {
        bisect,
        head: Some(&head),
        is_running: false,
        is_testing: false,
    }
    .says()
}

#[test]
fn bisect_banner__with_a_good_and_a_bad_and_c_checked_out_it_says_to_test_c() {
    let bisect = Bisect {
        bad: Some(commit('e')),
        good: vec![commit('a')],
        skipped: Vec::new(),
        remaining: Some(4),
    };
    assert_eq!(
        says(&bisect, 'c'),
        BannerSays::Test(String::from(
            "Bisect: test ccccccc \u{b7} 4 commits can still be the first bad one"
        ))
    );
    let only_bad = Bisect {
        good: Vec::new(),
        remaining: None,
        ..bisect.clone()
    };
    assert_eq!(says(&only_bad, 'e'), BannerSays::MarkGood);
    assert_eq!(says(&Bisect::default(), 'e'), BannerSays::MarkBad);
    let found = Bisect {
        remaining: Some(1),
        ..bisect
    };
    assert_eq!(says(&found, 'e'), BannerSays::Found(commit('e')));
}

#[test]
fn bisect_marks__each_mark_has_its_own_icon() {
    let icons: Vec<_> = [BisectMark::Good, BisectMark::Bad, BisectMark::Skipped]
        .into_iter()
        .map(|mark| marks_view(mark).0)
        .collect();
    assert_eq!(icons.len(), 3);
    assert_ne!(icons.first(), icons.get(1));
    assert_ne!(icons.get(1), icons.get(2));
}

/// The labels of the buttons of a banner, from the right.
fn labels(bisect: &Bisect, is_testing: bool) -> Vec<&'static str> {
    let head = commit('c');
    let banner = BisectBanner {
        bisect,
        head: Some(&head),
        is_running: is_testing,
        is_testing,
    };
    super::buttons(&banner.says(), banner.is_running)
        .into_iter()
        .map(|(label, _, _)| label)
        .collect()
}

#[test]
fn bisect_banner__with_a_good_and_a_bad_run_a_test_is_before_good_and_runs_bisect_run() {
    let bisect = Bisect {
        bad: Some(commit('e')),
        good: vec![commit('a')],
        skipped: Vec::new(),
        remaining: Some(4),
    };
    assert_eq!(
        labels(&bisect, false),
        ["End", "Skip", "Bad", "Good", "Run a test\u{2026}"]
    );
    let buttons = super::buttons(&BannerSays::Test(String::new()), false);
    let (_, tooltip, intent) = buttons.last().unwrap();
    assert_eq!(*tooltip, Some("git bisect run"));
    assert_eq!(
        *intent,
        crate::intent::Intent::Feature(crate::feature::FeatureIntent::Run(
            model::contract::FeatureId("bisect.run"),
            model::contract::Target::Head
        ))
    );
    let only_bad = Bisect {
        good: Vec::new(),
        remaining: None,
        ..bisect
    };
    assert_eq!(labels(&only_bad, false), ["End"]);
}

#[test]
fn bisect_banner__while_a_test_runs_it_says_so_and_has_stop_alone() {
    let bisect = Bisect {
        bad: Some(commit('e')),
        good: vec![commit('a')],
        skipped: Vec::new(),
        remaining: Some(4),
    };
    let head = commit('c');
    let banner = BisectBanner {
        bisect: &bisect,
        head: Some(&head),
        is_running: true,
        is_testing: true,
    };
    assert_eq!(banner.says(), BannerSays::Testing);
    let buttons = super::buttons(&banner.says(), true);
    assert_eq!(buttons.len(), 1);
    let (label, _, intent) = buttons.first().unwrap();
    assert_eq!(*label, "Stop");
    assert_eq!(
        *intent,
        crate::intent::Intent::Feature(crate::feature::FeatureIntent::Stop)
    );
    // A run that starts the bisect has nothing marked yet, and says the same.
    assert_eq!(labels(&Bisect::default(), true), ["Stop"]);
}
