//! Plain rules for choosing the active Explorer view and the next item.

/// How the chosen view was matched to the foreground window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    /// Its window is the active tab (Windows 11).
    ActiveTab,
    /// Its window is the top-level window itself.
    TopLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickError {
    NotFound,
    /// Several views claim the same window, so none can be trusted.
    Ambiguous,
}

/// Chooses which shell view belongs to what the user is looking at.
///
/// `candidates` holds each view's window handle. A match on the active tab wins.
/// A top-level match is accepted only when it is unique.
pub fn pick_view(
    candidates: &[isize],
    foreground: isize,
    active_tab: Option<isize>,
) -> Result<(usize, Match), PickError> {
    let matching = |window: isize| {
        let mut found = candidates
            .iter()
            .enumerate()
            .filter(move |&(_, &candidate)| candidate == window)
            .map(|(index, _)| index);
        (found.next(), found.next())
    };

    if let Some(tab) = active_tab {
        match matching(tab) {
            (Some(index), None) => return Ok((index, Match::ActiveTab)),
            (Some(_), Some(_)) => return Err(PickError::Ambiguous),
            (None, _) => {}
        }
    }
    match matching(foreground) {
        (Some(index), None) => Ok((index, Match::TopLevel)),
        (Some(_), Some(_)) => Err(PickError::Ambiguous),
        (None, _) => Err(PickError::NotFound),
    }
}

/// The item to select when moving from `focused` in a folder of `count` items.
///
/// Movement stops at both ends. `focused` is negative when nothing has focus.
pub fn neighbour(focused: i32, count: i32, forward: bool) -> Option<i32> {
    if count <= 0 {
        return None;
    }
    if focused < 0 {
        return Some(0);
    }
    let target = if forward {
        focused.checked_add(1)?
    } else {
        focused - 1
    };
    (0..count).contains(&target).then_some(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_tab_wins_over_other_tabs_of_the_same_window() {
        assert_eq!(
            pick_view(&[11, 12, 13], 1, Some(12)),
            Ok((1, Match::ActiveTab))
        );
    }

    #[test]
    fn top_level_match_is_used_without_tabs() {
        assert_eq!(pick_view(&[7, 1], 1, None), Ok((1, Match::TopLevel)));
        assert_eq!(pick_view(&[1], 1, Some(99)), Ok((0, Match::TopLevel)));
    }

    #[test]
    fn tabs_that_all_report_the_top_level_window_are_ambiguous() {
        assert_eq!(pick_view(&[1, 1], 1, Some(12)), Err(PickError::Ambiguous));
        assert_eq!(pick_view(&[12, 12], 1, Some(12)), Err(PickError::Ambiguous));
    }

    #[test]
    fn no_match_is_reported() {
        assert_eq!(pick_view(&[], 1, None), Err(PickError::NotFound));
        assert_eq!(pick_view(&[2, 3], 1, Some(4)), Err(PickError::NotFound));
    }

    #[test]
    fn navigation_stops_at_the_ends() {
        assert_eq!(neighbour(0, 3, true), Some(1));
        assert_eq!(neighbour(2, 3, true), None);
        assert_eq!(neighbour(0, 3, false), None);
        assert_eq!(neighbour(2, 3, false), Some(1));
        assert_eq!(neighbour(-1, 3, false), Some(0));
        assert_eq!(neighbour(-1, 0, true), None);
        assert_eq!(neighbour(i32::MAX, 3, true), None);
    }
}
