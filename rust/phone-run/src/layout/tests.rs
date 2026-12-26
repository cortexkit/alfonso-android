//! The iPhone's own tests of its arrangement (`WorkGraphLayoutTests`, `WorkGraphGroupingTests`), with their numbers.

use std::collections::BTreeSet;

use super::*;
use crate::{
    answer::{self, Graph},
    places::Places,
};

fn graph(sample: &str) -> Graph {
    let path = format!(
        "{}/fixtures/work-graph-v1/{sample}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let sample: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).expect("a sample")).expect("JSON");
    let (graph, _) = answer::answer(sample["reply"].to_string().as_bytes()).expect("an answer");
    graph
}

fn of(sample: &str) -> (Graph, Layout) {
    let graph = graph(sample);
    let layout = Layout::of(&graph.steps);
    (graph, layout)
}

fn step(id: &str, parents: &[&str]) -> Step {
    Step::plain(id, parents, id)
}

/// The names of each row with their places.
fn rows(graph: &Graph, layout: &Layout) -> Vec<Vec<String>> {
    let one = |step: &usize| {
        format!(
            "{}@{}",
            graph.steps[*step].name.as_str(),
            layout.spots[*step].x
        )
    };
    (layout.rows.iter())
        .map(|row| row.iter().map(one).collect())
        .collect()
}

/// The names of each row, in any order.
fn names(graph: &Graph, layout: &Layout) -> Vec<Vec<String>> {
    let one = |row: &Vec<usize>| {
        let mut names: Vec<String> = (row.iter())
            .map(|step| graph.steps[*step].name.as_str().to_owned())
            .collect();
        names.sort();
        names
    };
    layout.rows.iter().map(one).collect()
}

/// An arrangement by ids.
struct Named<'a>(&'a [Step], Layout);

impl<'a> Named<'a> {
    fn of(steps: &'a [Step]) -> Self {
        Self(steps, Layout::of(steps))
    }

    fn index(&self, id: &str) -> usize {
        self.0
            .iter()
            .position(|step| &*step.id == id)
            .expect("a step")
    }

    fn at(&self, id: &str) -> (usize, f64) {
        let spot = self.1.spots[self.index(id)];
        (spot.row, spot.x)
    }

    fn pairs(&self, edges: &[Edge]) -> Vec<(&str, &str)> {
        let id = |step: usize| &*self.0[step].id;
        edges
            .iter()
            .map(|edge| (id(edge.parent), id(edge.child)))
            .collect()
    }

    fn rows(&self) -> Vec<Vec<&str>> {
        let ids = |row: &Vec<usize>| row.iter().map(|step| &*self.0[*step].id).collect();
        self.1.rows.iter().map(ids).collect()
    }
}

#[test]
fn the_live_consult_fans_out_under_its_gather() {
    let (graph, layout) = of("live-consult");
    assert_eq!(
        rows(&graph, &layout),
        [
            vec!["Classify@1.5"],
            vec!["Gather@1.5"],
            vec!["Seat 1@0", "Seat 2@1", "Seat 3@2", "Seat 3 · attempt 2@3"],
        ]
    );
    assert_eq!((layout.width, layout.top_middle), (3.0, 1.5));
    let edge = |parent, child| Edge { parent, child };
    let expected = [edge(0, 1), edge(1, 2), edge(1, 3), edge(1, 4), edge(1, 5)];
    assert_eq!(layout.edges, expected);
    assert!(layout.cut_edges.is_empty());
}

#[test]
fn the_partitioned_consult_keeps_each_part_beneath_it() {
    let (graph, layout) = of("partitioned-consult");
    assert_eq!(
        rows(&graph, &layout),
        [
            vec!["Classify@1.5"],
            vec!["Part 1@1", "Part 2@2"],
            vec!["Gather@0.5", "Synthesis@1.5", "Gather@2.5"],
            vec!["Seat 1@0", "Seat 2@1", "Seat 1@2", "Seat 2@3"],
            vec!["Synthesis@0.5", "Synthesis@2.5"],
        ]
    );
    let named = Named(&graph.steps, layout);
    assert_eq!(named.at("attempt:ct_wg_split_p1:gather:-1::1:0"), (2, 0.5));
    assert_eq!(named.at("attempt:ct_wg_split_p2:gather:-1::1:0"), (2, 2.5));
    assert_eq!(
        named.at("attempt:ct_wg_split:synthesize:-1:aggregator:1:0"),
        (2, 1.5)
    );
    assert_eq!(
        named.at("attempt:ct_wg_split_p1:synthesize:-1:aggregator:1:0"),
        (4, 0.5)
    );
    assert_eq!(
        named.at("attempt:ct_wg_split_p2:synthesize:-1:aggregator:1:0"),
        (4, 2.5)
    );
    assert_eq!(named.1.edges.len(), 14);
}

/// The answer names a round's seats before the round, and a slice's verifier before the slice.
#[test]
fn the_campaign_is_laid_out_by_its_lines() {
    let (graph, layout) = of("campaign-slices-masons");
    assert_eq!(
        rows(&graph, &layout),
        [
            vec!["Gather@0.5"],
            vec!["Clarifying question@0.5"],
            vec!["Round 1@0.5"],
            vec!["Seat 1@0", "Seat 2@1"],
            vec!["Aggregate@0.5"],
            vec!["Slice plan@0.5", "Convergence decision@1.5"],
            vec!["Mint@0.5"],
            vec!["Slice 1: Move the loader into routing-core@0.5"],
            vec![
                "Slice 2: Point the module at the shared loader@0.5",
                "Verify slice 1@1.5",
                "Mason@2.5"
            ],
            vec!["Mason@0", "Mason · attempt 2@1"],
        ]
    );
    let named = Named(&graph.steps, layout);
    assert_eq!(named.at("execution:x_wg_s2a"), (9, 0.0));
    assert_eq!(named.at("execution:x_wg_s2b"), (9, 1.0));
    assert_eq!(named.1.edges.len(), 15);
}

#[test]
fn a_gather_that_was_tried_again_leads_on_only_from_its_last_attempt() {
    let (graph, layout) = of("retried-gather-consult");
    assert_eq!(
        names(&graph, &layout),
        [
            vec!["Classify"],
            vec!["Gather", "Gather · attempt 2", "Gather · attempt 3"],
            vec!["Seat 1", "Seat 2"],
            vec!["Synthesis"],
        ]
    );
    let of_kind = |word: &str| -> Vec<usize> {
        let named = |step: &&usize| graph.steps[**step].name.as_str().starts_with(word);
        let all: Vec<usize> = (0..graph.steps.len()).collect();
        all.iter().filter(named).copied().collect()
    };
    let attempts = of_kind("Gather");
    let mut columns: Vec<f64> = attempts.iter().map(|step| layout.spots[*step].x).collect();
    columns.sort_by(f64::total_cmp);
    assert_eq!(
        (columns[1] - columns[0], columns[2] - columns[1]),
        (1.0, 1.0)
    );
    for seat in of_kind("Seat") {
        let edge = Edge {
            parent: attempts[2],
            child: seat,
        };
        assert!(layout.edges.contains(&edge));
    }
    assert_eq!((layout.edges.len(), layout.cut_edges.len()), (7, 0));
}

/// The computer names twelve parents. A seat's line straight to the increment is implied by its way through the reader.
#[test]
fn a_consult_of_two_rounds_goes_through_its_increment() {
    let (graph, layout) = of("multi-round-consult");
    assert_eq!(
        names(&graph, &layout),
        [
            vec!["Classify"],
            vec!["Gather"],
            vec!["Round 1 · Seat 1", "Round 1 · Seat 2"],
            vec!["Reader · interpret"],
            vec!["Evidence increment · round 2"],
            vec!["Round 2 · Seat 1", "Round 2 · Seat 2"],
            vec!["Synthesis"],
        ]
    );
    assert_eq!((layout.edges.len(), layout.cut_edges.len()), (10, 0));
}

#[test]
fn a_campaign_of_two_rounds_gathers_again_between_them() {
    let (graph, layout) = of("multi-round-campaign");
    assert_eq!(
        names(&graph, &layout),
        [
            vec!["Gather"],
            vec!["Round 1"],
            vec!["Ruling application"],
            vec!["Seat 1", "Seat 2"],
            vec!["Aggregate"],
            vec!["Regather", "Round 2"],
            vec!["Seat 1", "Seat 2"],
            vec!["Aggregate"],
        ]
    );
    assert_eq!((layout.edges.len(), layout.cut_edges.len()), (12, 0));
}

#[test]
fn a_capped_campaign_shows_no_round_that_it_never_ran() {
    let (graph, layout) = of("capped-campaign");
    assert_eq!(
        names(&graph, &layout),
        [
            vec!["Gather"],
            vec!["Round 1"],
            vec!["Seat 1", "Seat 2"],
            vec!["Aggregate"],
            vec![
                "Campaign slice dispatch",
                "Convergence decision",
                "Slice plan"
            ],
        ]
    );
    assert_eq!((layout.edges.len(), layout.cut_edges.len()), (8, 0));
}

#[test]
fn lines_to_steps_that_were_left_out_are_skipped() {
    let steps = [
        step("a", &[]),
        step("b", &["a", "omitted-1"]),
        step("c", &["omitted-2"]),
    ];
    let layout = Named::of(&steps);
    assert_eq!(
        ["a", "b", "c"].map(|id| layout.at(id)),
        [(0, 0.0), (1, 0.0), (0, 1.0)]
    );
    assert_eq!(layout.pairs(&layout.1.edges), [("a", "b")]);
    assert!(layout.1.cut_edges.is_empty());
    assert_eq!(layout.1.top_middle, 0.5);
}

#[test]
fn a_later_attempt_stands_beside_the_one_before() {
    let steps = [
        step("p", &[]),
        step("q", &[]),
        Step::plain("a1", &["p"], "Seat 1"),
        Step::plain("b", &["p"], "Seat 2"),
        Step::plain("a3", &["p"], "Seat 1 · attempt 3"),
        Step::plain("c", &["p"], "Seat 3"),
        Step::plain("a2", &["p"], "Seat 1 · attempt 2"),
        Step::plain("other", &["q"], "Seat 2 · attempt 2"),
        Step::plain("d", &["p"], "Designer · session 2 · turn 1"),
    ];
    let layout = Named::of(&steps);
    assert_eq!(
        layout.rows(),
        [
            vec!["p", "q"],
            vec!["a1", "a2", "a3", "b", "c", "d", "other"]
        ]
    );
    let x = |id| layout.at(id).1;
    assert_eq!(x("a2") - x("a1"), 1.0);
    assert_eq!(x("a3") - x("a2"), 1.0);
    assert_eq!(x("other") - x("d"), 1.0);
}

#[test]
fn an_audit_of_several_rounds_reads_down_its_middle() {
    let steps = [
        step("classify", &[]),
        step("gather", &["classify"]),
        step("r1s1", &["gather"]),
        step("r1s2", &["gather"]),
        step("gather2", &["r1s1", "r1s2"]),
        step("r2s1", &["gather2"]),
        step("r2s2", &["gather2"]),
        step("synthesis", &["r2s1", "r2s2"]),
    ];
    let layout = Named::of(&steps);
    assert_eq!(
        layout.rows(),
        [
            vec!["classify"],
            vec!["gather"],
            vec!["r1s1", "r1s2"],
            vec!["gather2"],
            vec!["r2s1", "r2s2"],
            vec!["synthesis"],
        ]
    );
    let x = |id| layout.at(id).1;
    assert_eq!(
        ["classify", "gather", "gather2", "synthesis"].map(x),
        [0.5; 4]
    );
    assert_eq!(["r1s1", "r2s1"].map(x), [0.0; 2]);
    assert_eq!(["r1s2", "r2s2"].map(x), [1.0; 2]);
    assert_eq!((layout.1.edges.len(), layout.1.top_middle), (9, 0.5));
}

#[test]
fn a_crowded_row_spreads_around_where_it_aims() {
    assert_eq!(spread_apart(&[0.0, 0.0, 0.0]), [-1.0, 0.0, 1.0]);
    assert_eq!(spread_apart(&[0.0, 5.0]), [0.0, 5.0]);
    assert_eq!(spread_apart(&[0.0, 0.5]), [-0.25, 0.75]);
    let crowded = spread_apart(&[-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 0.5]);
    assert!(crowded.windows(2).all(|two| two[1] - two[0] >= 1.0 - 1e-9));
    assert_eq!(spread_apart(&[]), [0.0; 0]);
}

#[test]
fn names_say_which_attempt_it_is() {
    assert_eq!(attempt("Mason · attempt 2"), ("Mason", 2));
    assert_eq!(attempt("Seat 3 · attempt 12"), ("Seat 3", 12));
    assert_eq!(attempt("Mason"), ("Mason", 1));
    let designer = "Designer · session 2 · turn 1";
    assert_eq!(attempt(designer), (designer, 1));
    assert_eq!(attempt("Mason · attempt x"), ("Mason · attempt x", 1));
    assert_eq!(attempt("Mason · attempt 1"), ("Mason · attempt 1", 1));
}

#[test]
fn a_step_stands_under_the_middle_of_its_parents() {
    let first_row = ["r1", "r2", "r3", "r4", "r5"].map(|id| step(id, &[]));
    let under = step("under-r5", &["r5"]);
    let between = step("between", &["r2", "r4"]);
    for last in [[under.clone(), between.clone()], [between, under]] {
        let steps = [first_row.to_vec(), last.to_vec()].concat();
        let layout = Named::of(&steps);
        assert_eq!(layout.at("under-r5"), (1, 4.0));
        assert_eq!(layout.at("between"), (1, 2.0));
    }
}

#[test]
fn implied_lines_are_left_out() {
    let mut steps = vec![step("mint", &[])];
    for index in 1..=6 {
        let slice = format!("s{index}");
        let before: Vec<String> = (1..index).map(|index| format!("s{index}")).collect();
        let parents: Vec<&str> = std::iter::once("mint")
            .chain(before.iter().map(|id| &**id))
            .collect();
        steps.push(step(&slice, &parents));
        steps.push(step(&format!("m{index}"), &[&slice]));
    }
    let layout = Named::of(&steps);
    let edges = layout.pairs(&layout.1.edges);
    assert_eq!(edges.len(), 12);
    assert!(!edges.contains(&("s1", "s3")) && !edges.contains(&("mint", "s2")));
    assert!(edges.contains(&("s2", "s3")) && edges.contains(&("mint", "s1")));
    assert!(layout.1.width <= 1.0, "{} wide", layout.1.width);
    for index in 2..=6 {
        let row = |index: usize| layout.at(&format!("s{index}")).0;
        assert_eq!(row(index), row(index - 1) + 1);
    }
}

#[test]
fn parents_that_dont_reach_each_other_both_stay() {
    let steps = [
        step("a", &[]),
        step("b", &[]),
        step("c", &["a", "b"]),
        step("d", &["a", "c"]),
    ];
    let layout = Named::of(&steps);
    assert_eq!(
        layout.pairs(&layout.1.edges),
        [("a", "c"), ("b", "c"), ("c", "d")]
    );
}

#[test]
fn rows_follow_the_longest_way() {
    let steps = [
        step("root", &[]),
        step("mid", &["root"]),
        step("late", &["mid"]),
        step("join", &["root", "late"]),
    ];
    assert_eq!(Named::of(&steps).at("join").0, 3);
}

#[test]
fn a_circle_is_always_cut_at_the_same_place() {
    let steps = [
        step("r", &[]),
        step("a", &["r", "c"]),
        step("b", &["a"]),
        step("c", &["b"]),
        step("x", &["y"]),
        step("y", &["x"]),
        step("self", &["self"]),
    ];
    let layout = Named::of(&steps);
    assert_eq!(
        layout.pairs(&layout.1.cut_edges),
        [("c", "a"), ("y", "x"), ("self", "self")]
    );
    assert_eq!(layout.at("r"), (0, 0.0));
    let row = |id| layout.at(id).0;
    assert_eq!(
        ["a", "b", "c", "x", "y", "self"].map(row),
        [1, 2, 3, 0, 1, 0]
    );
    assert!(!layout.pairs(&layout.1.edges).contains(&("c", "a")));
    assert_eq!(Layout::of(&steps), layout.1);
}

#[test]
fn a_long_circle_comes_to_an_end() {
    let count = 500;
    let before = |index: usize| format!("n{}", (index + count - 1) % count);
    let steps: Vec<Step> = (0..count)
        .map(|index| step(&format!("n{index}"), &[&before(index)]))
        .collect();
    let layout = Named::of(&steps);
    assert_eq!(layout.1.spots.len(), count);
    assert_eq!(layout.pairs(&layout.1.cut_edges), [("n499", "n0")]);
    assert_eq!(layout.at("n499").0, count - 1);
}

/// A graph in the shape of a run, by the iPhone's own random numbers: steps that fan out and join, later attempts, and parents that
/// were left out.
fn large(count: usize, seed: u64) -> Vec<Step> {
    let mut state = seed;
    let mut below = |bound: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((state >> 33) % bound as u64) as usize
    };
    let mut steps: Vec<Step> = Vec::new();
    for index in 0..count {
        let id = format!("n{index}");
        if index == 0 {
            steps.push(step(&id, &[]));
            continue;
        }
        if index > 4 && below(10) == 0 {
            let before = &steps[index - 1 - below(3)];
            let parents: Vec<&str> = before.parents.iter().map(|id| &**id).collect();
            let name = format!("{} · attempt 2", before.name.as_str());
            let again = Step::plain(&id, &parents, &name);
            steps.push(again);
            continue;
        }
        let mut parents = Vec::new();
        for _ in 0..1 + below(3) {
            let back = 1 + below(index.min(20));
            parents.push(format!("n{}", index - back));
        }
        if below(50) == 0 {
            parents.push(format!("omitted-{index}"));
        }
        let parents: Vec<&str> = parents.iter().map(|id| &**id).collect();
        steps.push(Step::plain(&id, &parents, &format!("Step {index}")));
    }
    steps
}

#[test]
fn a_thousand_steps_all_have_their_place_and_always_the_same() {
    for seed in [7, 11] {
        let steps = large(1_000, seed);
        let layout = Layout::of(&steps);
        assert_eq!(layout.spots.len(), 1_000);
        assert_eq!(layout.rows.iter().map(Vec::len).sum::<usize>(), 1_000);
        assert_eq!(Layout::of(&steps), layout);
    }
}

fn without_groups(steps: &[Step]) -> Vec<Step> {
    let mut steps = steps.to_vec();
    steps.iter_mut().for_each(|step| step.group = None);
    steps
}

#[test]
fn groups_change_neither_rows_nor_lines() {
    let (graph, layout) = of("grouped-rounds-and-retries");
    let old = Layout::of(&without_groups(&graph.steps));
    assert_eq!(
        (&layout.edges, &layout.cut_edges),
        (&old.edges, &old.cut_edges)
    );
    let rows = |layout: &Layout| layout.spots.iter().map(|spot| spot.row).collect::<Vec<_>>();
    assert_eq!(rows(&layout), rows(&old));
    let names: BTreeSet<&str> = (layout.regions.iter())
        .map(|region| graph.steps[region.header].name.as_str())
        .collect();
    let expected = ["Round 1", "Round 2", "Slice 1: Draw the delegation tree"];
    assert_eq!(names, expected.into());
    let mut members: Vec<usize> = layout
        .regions
        .iter()
        .flat_map(|region| region.members.clone())
        .collect();
    members.sort_unstable();
    let grouped: Vec<usize> = (0..graph.steps.len())
        .filter(|step| graph.steps[*step].group.is_some())
        .collect();
    assert_eq!(members, grouped);
}

#[test]
fn the_steps_of_a_group_stand_side_by_side() {
    let mut steps = [
        Step::plain("round", &[], "Round"),
        Step::plain("a", &["round"], "Seat"),
        Step::plain("outside", &["round"], "Outside"),
        Step::plain("retry", &["round"], "Seat · attempt 2"),
    ];
    steps[1].group = Some("round".into());
    steps[3].group = Some("round".into());
    let layout = Named::of(&steps);
    assert_eq!(layout.rows()[1], ["a", "retry", "outside"]);
    assert_eq!(layout.1.regions.len(), 1);
    assert_eq!(layout.1.regions[0].members, [1, 3]);
}

#[test]
fn a_group_that_was_left_out_changes_nothing() {
    let (graph, layout) = of("truncated-round-group");
    assert!(graph.whole.is_cut && graph.steps.len() == 1_000);
    let seat = graph
        .steps
        .iter()
        .find(|step| step.group.is_some())
        .expect("a seat");
    assert!(
        !graph
            .steps
            .iter()
            .any(|step| Some(&*step.id) == seat.group.as_deref())
    );
    assert!(layout.regions.is_empty());
    assert_eq!(layout, Layout::of(&without_groups(&graph.steps)));
}

#[test]
fn grounds_hold_their_cards_and_their_name_and_nothing_else() {
    for sample in [
        "grouped-rounds-and-retries",
        "campaign-slices-masons",
        "multi-round-campaign",
    ] {
        let (_, layout) = of(sample);
        assert!(!layout.regions.is_empty());
        let places = Places::of(&layout, 100);
        for region in &layout.regions {
            let ground = places.ground(region);
            for (step, spot) in layout.spots.iter().enumerate() {
                let card = places.card(*spot);
                if region.members.contains(&step) {
                    assert!(ground.left < card.left && card.right() < ground.right());
                    assert!(card.top >= ground.top + 28.0 && card.bottom() < ground.bottom());
                } else {
                    assert!(!ground.meets(&card), "{sample}");
                }
            }
        }
    }
}
