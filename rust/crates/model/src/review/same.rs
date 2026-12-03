//! Which conflicts of the review are the same conflict as another (`review.same`): those with the same fingerprint,
//! in one file or in several.

use std::collections::BTreeMap;

/// Where a conflict is on the page of the review.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SamePlace {
    /// The place of its file among the files of the page, from 0.
    pub file: usize,
    /// Its place among the conflicts of that file, from 0.
    pub conflict: usize,
}

/// For each conflict of each file of the page, the other conflicts that are the same, in the order of the page: those
/// with its fingerprint (`review.fingerprint`), in its file and in the others. It takes the fingerprints of the
/// conflicts of each file, in the order of the page.
///
/// Feature: review.same
#[must_use]
pub fn same_conflicts(fingerprints: &[Vec<&str>]) -> Vec<Vec<Vec<SamePlace>>> {
    let mut places: BTreeMap<&str, Vec<SamePlace>> = BTreeMap::new();
    for (file, conflicts) in fingerprints.iter().enumerate() {
        for (conflict, fingerprint) in conflicts.iter().enumerate() {
            places
                .entry(fingerprint)
                .or_default()
                .push(SamePlace { file, conflict });
        }
    }
    fingerprints
        .iter()
        .enumerate()
        .map(|(file, conflicts)| {
            conflicts
                .iter()
                .enumerate()
                .map(|(conflict, fingerprint)| {
                    let own = SamePlace { file, conflict };
                    places
                        .get(fingerprint)
                        .map(|same| same.iter().copied().filter(|place| *place != own).collect())
                        .unwrap_or_default()
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

    use super::*;

    /// A place of the page.
    fn at(file: usize, conflict: usize) -> SamePlace {
        SamePlace { file, conflict }
    }

    #[test]
    fn review_same__of_3_conflicts_of_a_file_the_first_and_the_third_are_the_same_and_the_second_is_alone() {
        let same = same_conflicts(&[vec!["aa", "bb", "aa"]]);
        assert_eq!(same, [vec![vec![at(0, 2)], vec![], vec![at(0, 0)]]]);
    }

    #[test]
    fn review_same__the_same_conflict_in_two_files_names_the_others_in_the_order_of_the_page() {
        let same = same_conflicts(&[vec!["aa"], vec!["aa"]]);
        assert_eq!(same, [vec![vec![at(1, 0)]], vec![vec![at(0, 0)]]]);
        let same = same_conflicts(&[vec!["aa", "cc", "aa"], vec!["bb", "aa"]]);
        assert_eq!(
            same,
            [
                vec![vec![at(0, 2), at(1, 1)], vec![], vec![at(0, 0), at(1, 1)]],
                vec![vec![], vec![at(0, 0), at(0, 2)]],
            ]
        );
    }

    #[test]
    fn review_same__conflicts_whose_fingerprints_differ_and_the_only_conflict_of_a_page_are_the_same_as_none() {
        assert_eq!(
            same_conflicts(&[vec!["aa", "ab"], vec!["ba"]]),
            [vec![vec![], vec![]], vec![vec![]]]
        );
        assert_eq!(same_conflicts(&[vec!["aa"]]), [vec![vec![]]]);
        assert_eq!(same_conflicts(&[]), Vec::<Vec<Vec<SamePlace>>>::new());
    }
}
