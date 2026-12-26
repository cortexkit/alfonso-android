//! Which pictures the pages need, in which order.

use phone_pictures::{Effort, Use, Want};
use phone_views::{Portraits, Portrayed};

use crate::kotlin::View;

/// So many Fonsos on each side of the chosen one get their pictures before the dock comes near them.
const BESIDE: usize = 30;
/// Home on a desk has many cards in reach, starting from the beginning of the rail.
const HOME_CARDS: usize = 40;

/// All rows that show a face.
///
/// First the open question or approval, whose head shows `asker`, and the call page's large creature (`call`, only while a
/// page of a call is open), and what the pages of the features show, in their order. Then the page
/// in front, then the dock from the chosen Fonso outwards, then what waits. The rest of the dock follows, and nothing is done for it: it
/// shows what lies on the storage.
pub(crate) fn wants(
    portraits: &Portraits,
    asker: Option<&Portrayed>,
    call: Option<Want>,
    of_features: &[Want],
    view: &View,
    is_desk: bool,
    chat_has_board: bool,
) -> Vec<Want> {
    let bell = || (portraits.bell.iter()).filter_map(|its| want(its, Use::List, Effort::Make));
    let mut wants = Vec::with_capacity(portraits.dock.len() + 2 * portraits.bell.len() + 1);
    wants.extend(asker.and_then(|its| want(its, Use::Sheet, Effort::Make)));
    wants.extend(call);
    wants.extend(of_features.iter().cloned());
    if is_desk && *view == View::Home {
        let (cards, more) = portraits
            .dock
            .split_at(portraits.dock.len().min(HOME_CARDS));
        wants.extend(
            cards
                .iter()
                .filter_map(|its| want(its, Use::Dock, Effort::Make)),
        );
        wants.extend(bell());
        wants.extend(
            more.iter()
                .filter_map(|its| want(its, Use::Dock, Effort::IfThere)),
        );
        return wants;
    }
    let page = || {
        portraits
            .page
            .iter()
            .filter_map(|its| want(its, Use::Dock, Effort::Make))
    };
    match view {
        _ if chat_has_board => {
            wants.extend(page());
            wants.extend(bell());
        }
        View::Fonso(fonso) | View::Details(fonso) => {
            // The row on its page is the one of the home page, with the same face.
            wants.extend(page());
            wants.extend(bell().filter(|its| its.fonso == *fonso));
        }
        View::Bell => wants.extend(bell()),
        // The sheet shows the faces of the dock.
        View::Share { .. }
        | View::Fields
        | View::Calls
        | View::Shortcuts
        | View::App
        | View::Filter
        | View::Home
        | View::Rooms
        | View::Room(_)
        | View::Question
        | View::Approval
        | View::Notes
        | View::Version
        | View::Document
        | View::Account
        | View::Chat
        | View::Commands
        | View::Step
        | View::Search
        | View::Permissions
        | View::Record
        | View::Storage
        // It names what it shows.
        | View::Feature(_) => {}
    }

    // While nobody is chosen, the dock stands at its beginning.
    let middle = portraits.chosen.unwrap_or(0);
    let mut near: Vec<(usize, &Portrayed)> = (portraits.dock.iter().enumerate())
        .map(|(place, its)| (place.abs_diff(middle), its))
        .collect();
    // Of two that are equally far away the left one comes first.
    near.sort_by_key(|(distance, _)| *distance);
    let far = near.split_off(near.partition_point(|(distance, _)| *distance <= BESIDE));
    let in_dock = |effort| move |(_, its): (usize, &Portrayed)| want(its, Use::Dock, effort);
    wants.extend(near.into_iter().filter_map(in_dock(Effort::Make)));
    if !chat_has_board {
        wants.extend(bell());
    }
    wants.extend(far.into_iter().filter_map(in_dock(Effort::IfThere)));
    // One that is named twice counts where it stands first.
    wants
}

fn want(its: &Portrayed, place: Use, effort: Effort) -> Option<Want> {
    Some(Want {
        fonso: its.fonso.clone(),
        place,
        picture: its.picture.clone()?,
        mood: its.mood,
        effort,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use phone_views::{Mood, Picture};

    use super::*;

    fn portrayed(number: usize) -> Portrayed {
        let picture = Picture {
            kind: "creature.wild".into(),
            version: Some(1),
            fingerprint: format!("{number:016x}").into(),
            computers: ["studio".into()].into(),
        };
        Portrayed {
            fonso: number.to_string().into(),
            // Every seventh has none.
            picture: (number % 7 != 6).then(|| Arc::new(picture)),
            mood: Mood::Neutral,
        }
    }

    fn portraits() -> Portraits {
        Portraits {
            page: None,
            dock: (0..100).map(portrayed).collect(),
            chosen: Some(50),
            bell: [70, 3, 50].map(portrayed).to_vec(),
        }
    }

    /// The first ones that are made, as numbers, with a star for the size of the bell.
    fn first(portraits: &Portraits, view: &View, count: usize) -> String {
        let wants = wants(portraits, None, None, &[], view, false, false)
            .into_iter()
            .take(count);
        let names = wants.map(|want| {
            assert_eq!(want.effort, Effort::Make);
            let star = if want.place == Use::List { "*" } else { "" };
            format!("{}{star}", want.fonso)
        });
        names.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_page_in_front_comes_first_and_then_the_dock_from_its_middle() {
        let mut all = portraits();
        assert_eq!(first(&all, &View::Home, 6), "50 49 51 52 47 53");
        assert_eq!(first(&all, &View::Bell, 5), "70* 3* 50* 50 49");
        all.page = Some(portrayed(3));
        let page = View::Fonso("3".into());
        assert_eq!(first(&all, &page, 5), "3 3* 50 49 51");
        let question = wants(
            &all,
            Some(&portrayed(9)),
            None,
            &[],
            &View::Question,
            false,
            false,
        );
        assert_eq!(
            (question[0].fonso.as_str(), question[0].place),
            ("9", Use::Sheet)
        );
        assert_eq!(question[1].fonso.as_str(), "50");
        all.chosen = None;
        assert_eq!(first(&all, &View::Rooms, 3), "0 1 2");
    }

    #[test]
    fn thirty_on_each_side_and_the_bell_are_made_and_the_rest_is_shown_if_its_there() {
        let wants = wants(&portraits(), None, None, &[], &View::Home, false, false);
        let made: Vec<_> = (wants.iter())
            .filter(|want| want.effort == Effort::Make)
            .collect();
        let dock = made.iter().filter(|want| want.place == Use::Dock);
        let with_a_picture = (20..=80).filter(|number| number % 7 != 6).count();
        assert_eq!(dock.count(), with_a_picture);
        let bell = made.iter().rev().take(3).rev();
        let bell: Vec<_> = bell.map(|want| want.fonso.as_str()).collect();
        assert_eq!(bell, ["70", "3", "50"]);
        let all = (0..100).filter(|number| number % 7 != 6).count();
        assert_eq!(wants.len(), all + 3);
    }

    #[test]
    fn desk_home_makes_the_first_forty_cards_in_order_not_those_nearest_the_choice() {
        let wants = wants(&portraits(), None, None, &[], &View::Home, true, false);
        let cards = wants.iter().filter(|want| want.place == Use::Dock);
        let made: Vec<_> = cards
            .filter(|want| want.effort == Effort::Make)
            .map(|want| want.fonso.as_str().parse::<usize>().unwrap())
            .collect();
        assert_eq!(
            made,
            (0..40).filter(|number| number % 7 != 6).collect::<Vec<_>>()
        );
        assert!(wants.iter().any(|want| want.fonso.as_str() == "50"
            && want.place == Use::Dock
            && want.effort == Effort::IfThere));
    }

    #[test]
    fn desk_chat_makes_its_board_picture_before_the_bell_and_rail() {
        let mut shown = portraits();
        shown.page = Some(portrayed(35));
        let wants = wants(&shown, None, None, &[], &View::Chat, true, true);
        let order: Vec<_> = wants
            .iter()
            .take(6)
            .map(|want| (want.fonso.as_str(), want.place, want.effort))
            .collect();
        assert_eq!(
            order,
            [
                ("35", Use::Dock, Effort::Make),
                ("70", Use::List, Effort::Make),
                ("3", Use::List, Effort::Make),
                ("50", Use::List, Effort::Make),
                ("50", Use::Dock, Effort::Make),
                ("49", Use::Dock, Effort::Make),
            ]
        );
    }

    #[test]
    fn the_call_page_has_its_own_size_only_while_it_wants_one() {
        let mut creature = want(&portrayed(7), Use::Call, Effort::Make).unwrap();
        creature.mood = Mood::Working;
        let with_call = wants(
            &portraits(),
            None,
            Some(creature),
            &[],
            &View::Chat,
            false,
            false,
        );
        assert_eq!(
            (
                with_call[0].fonso.as_str(),
                with_call[0].place,
                with_call[0].mood,
                with_call[0].effort
            ),
            ("7", Use::Call, Mood::Working, Effort::Make)
        );
        assert_eq!(
            with_call
                .iter()
                .filter(|want| want.place == Use::Call)
                .count(),
            1,
            "only the one Fonso on the call page gets the large size"
        );

        let without = wants(&portraits(), None, None, &[], &View::Chat, false, false);
        assert!(!without.iter().any(|want| want.place == Use::Call));
    }
}
