//! Exhaustive verification of Three-Harmony and Three-Meeting detection across all
//! 12^4 = 20,736 four-branch combinations (zero false positives, zero false negatives).

use yiji_bazi_core::{EarthlyBranch, HeavenlyStem, Pillar, build_relation_graph};

const TRIPLES: [[EarthlyBranch; 3]; 8] = [
    [EarthlyBranch::Shen, EarthlyBranch::Zi, EarthlyBranch::Chen],
    [EarthlyBranch::Hai, EarthlyBranch::Mao, EarthlyBranch::Wei],
    [EarthlyBranch::Yin, EarthlyBranch::Wu, EarthlyBranch::Xu],
    [EarthlyBranch::Si, EarthlyBranch::You, EarthlyBranch::Chou],
    [EarthlyBranch::Hai, EarthlyBranch::Zi, EarthlyBranch::Chou],
    [EarthlyBranch::Yin, EarthlyBranch::Mao, EarthlyBranch::Chen],
    [EarthlyBranch::Si, EarthlyBranch::Wu, EarthlyBranch::Wei],
    [EarthlyBranch::Shen, EarthlyBranch::You, EarthlyBranch::Xu],
];

fn truth(branches: [EarthlyBranch; 4], triple: [EarthlyBranch; 3]) -> bool {
    let mut used = [false; 4];
    for want in triple {
        match (0..4).find(|&i| !used[i] && branches[i] == want) {
            Some(i) => used[i] = true,
            None => return false,
        }
    }
    true
}

#[test]
fn triple_detection_matches_truth_on_every_branch_combination() {
    let all: [EarthlyBranch; 12] = [
        EarthlyBranch::Zi,
        EarthlyBranch::Chou,
        EarthlyBranch::Yin,
        EarthlyBranch::Mao,
        EarthlyBranch::Chen,
        EarthlyBranch::Si,
        EarthlyBranch::Wu,
        EarthlyBranch::Wei,
        EarthlyBranch::Shen,
        EarthlyBranch::You,
        EarthlyBranch::Xu,
        EarthlyBranch::Hai,
    ];
    for &a in &all {
        for &b in &all {
            for &c in &all {
                for &d in &all {
                    let branches = [a, b, c, d];
                    let pillars: Vec<Pillar> = branches
                        .iter()
                        .map(|&br| Pillar::new(HeavenlyStem::Jia, br))
                        .collect();
                    let graph = build_relation_graph(&pillars, "test");
                    let actual = graph
                        .edges
                        .iter()
                        .filter(|e| e.kind == "three-harmony" || e.kind == "three-meeting")
                        .count();
                    let expected = TRIPLES.iter().filter(|&&t| truth(branches, t)).count();
                    assert_eq!(actual, expected, "mismatch on {branches:?}");
                }
            }
        }
    }
}
