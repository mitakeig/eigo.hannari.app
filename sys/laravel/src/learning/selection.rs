//! Question selection (spec §6).
//!
//! Round of 5: 3 from weak topics (lowest mastery), 1 due review, 1 from a strong topic.
//! Never a repeat inside a round; approved questions only; recently asked questions are avoided.
//!
//! Fallback rules (so a round is as full as the question bank allows):
//! - no usable due review → that slot goes to a weak topic (4 weak);
//! - a weak/strong slot with no fresh question in its topics → filled from any fresh question;
//! - still short → recently asked questions are allowed as a last resort;
//! - fewer than 5 approved questions in total → the round has as many as exist.
//!
//! "Weak" order: measured topics from lowest to highest mastery, then topics not measured yet
//! (in the order given), then topics unknown to `mastery`. One question per topic per pass, so the
//! three weak questions come from three different topics when possible.
//!
//! A due review may be a recently asked question (reviews are exempt from the recency filter).

use std::collections::HashSet;

use super::mastery::{self, Status, TopicMastery};
use super::rng::Rng;

pub const ROUND_SIZE: usize = 5;
pub const WEAK_SLOTS: usize = 3;

pub const DIAGNOSTIC_SIZE: usize = 30;
pub const DIAGNOSTIC_MIN_PER_TOPIC: usize = 2;
pub const DIAGNOSTIC_MAX_PER_TOPIC: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub question_id: u64,
    pub topic_id: u64,
    /// Only `approved` questions are ever chosen. (Draft and retired ones must never reach a student.)
    pub approved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Weak,
    Review,
    Strong,
    /// Fallback fill, or a diagnostic question.
    Filler,
    /// A question of the weekend boss round (see `boss`).
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    pub question_id: u64,
    pub topic_id: u64,
    pub slot: Slot,
}

pub struct RoundInput<'a> {
    pub candidates: &'a [Candidate],
    /// Mastery for all topics, in `sort_order`.
    pub mastery: &'a [TopicMastery],
    /// Question ids with a due review, most urgent first.
    pub due_reviews: &'a [u64],
    /// Questions asked recently (to avoid).
    pub recent: &'a [u64],
    pub seed: u64,
}

struct Pool {
    items: Vec<Candidate>,
    recent: HashSet<u64>,
    taken: HashSet<u64>,
}

impl Pool {
    fn new(candidates: &[Candidate], recent: &[u64]) -> Pool {
        let mut seen = HashSet::new();
        let items = candidates
            .iter()
            .filter(|c| c.approved && seen.insert(c.question_id))
            .copied()
            .collect();
        Pool {
            items,
            recent: recent.iter().copied().collect(),
            taken: HashSet::new(),
        }
    }

    fn available(&self, topic: Option<u64>, allow_recent: bool) -> Vec<Candidate> {
        self.items
            .iter()
            .filter(|c| {
                !self.taken.contains(&c.question_id)
                    && topic.is_none_or(|t| c.topic_id == t)
                    && (allow_recent || !self.recent.contains(&c.question_id))
            })
            .copied()
            .collect()
    }

    fn take_random(&mut self, rng: &mut Rng, topic: Option<u64>, allow_recent: bool, slot: Slot) -> Option<Pick> {
        let options = self.available(topic, allow_recent);
        if options.is_empty() {
            return None;
        }
        let c = options[rng.below(options.len())];
        self.taken.insert(c.question_id);
        Some(Pick {
            question_id: c.question_id,
            topic_id: c.topic_id,
            slot,
        })
    }
}

/// Topics from weakest to strongest-or-unknown, as described in the module docs.
fn weak_order(mastery: &[TopicMastery], pool: &Pool) -> Vec<u64> {
    let mut order: Vec<u64> = mastery::weakest_first(mastery).iter().map(|m| m.topic_id).collect();
    for m in mastery.iter().filter(|m| m.status == Status::NotMeasured) {
        order.push(m.topic_id);
    }
    let mut unknown: Vec<u64> = pool
        .items
        .iter()
        .map(|c| c.topic_id)
        .filter(|t| !order.contains(t))
        .collect();
    unknown.sort();
    unknown.dedup();
    order.extend(unknown);
    order
}

pub fn select_round(input: &RoundInput) -> Vec<Pick> {
    let mut rng = Rng::new(input.seed);
    let mut pool = Pool::new(input.candidates, input.recent);
    let mut picks: Vec<Pick> = Vec::new();

    // 1 due review (exempt from the recency filter; must be approved).
    if let Some(c) = input
        .due_reviews
        .iter()
        .find_map(|id| pool.items.iter().find(|c| c.question_id == *id))
        .copied()
    {
        pool.taken.insert(c.question_id);
        picks.push(Pick {
            question_id: c.question_id,
            topic_id: c.topic_id,
            slot: Slot::Review,
        });
    }

    // 3 weak (4 when there was no review): one question per topic per pass, weakest first.
    let weak_needed = WEAK_SLOTS + usize::from(picks.is_empty());
    let order = weak_order(input.mastery, &pool);
    let mut weak_done = 0;
    while weak_done < weak_needed {
        let mut progressed = false;
        for &topic in &order {
            if weak_done == weak_needed {
                break;
            }
            if let Some(p) = pool.take_random(&mut rng, Some(topic), false, Slot::Weak) {
                picks.push(p);
                weak_done += 1;
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }

    // 1 strong: the highest-mastery measured topic, preferring one not used by the weak picks.
    let weak_topics: HashSet<u64> = picks
        .iter()
        .filter(|p| p.slot == Slot::Weak)
        .map(|p| p.topic_id)
        .collect();
    let mut strongest: Vec<u64> = mastery::weakest_first(input.mastery)
        .iter()
        .rev()
        .map(|m| m.topic_id)
        .collect();
    strongest.sort_by_key(|t| weak_topics.contains(t)); // stable: unused topics first
    for topic in strongest {
        if let Some(p) = pool.take_random(&mut rng, Some(topic), false, Slot::Strong) {
            picks.push(p);
            break;
        }
    }

    // Fill the rest: fresh questions first, then recent ones as a last resort.
    for allow_recent in [false, true] {
        while picks.len() < ROUND_SIZE {
            match pool.take_random(&mut rng, None, allow_recent, Slot::Filler) {
                Some(p) => picks.push(p),
                None => break,
            }
        }
    }

    picks.truncate(ROUND_SIZE);
    rng.shuffle(&mut picks);
    picks
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticPlan {
    pub picks: Vec<Pick>,
    /// Topics that could not give `DIAGNOSTIC_MIN_PER_TOPIC` questions (including topics with none).
    /// The admin should add questions there; the diagnostic still runs with what exists.
    pub short_topics: Vec<u64>,
}

/// 30 questions, 2–4 per topic, from all topics. A topic with fewer than 2 approved questions
/// gives what it has and is reported in `short_topics`. When topics have spare questions the
/// remaining slots are spread one per topic per pass, up to 4 each. If the bank holds fewer than
/// 30 usable questions, the diagnostic is shorter.
pub fn select_diagnostic(all_topic_ids: &[u64], candidates: &[Candidate], seed: u64) -> DiagnosticPlan {
    let mut rng = Rng::new(seed);
    let pool = Pool::new(candidates, &[]);

    let mut topics: Vec<u64> = all_topic_ids.to_vec();
    topics.sort();
    topics.dedup();
    rng.shuffle(&mut topics); // which topics get the extra questions varies with the seed

    let mut by_topic: Vec<(u64, Vec<Candidate>)> = topics
        .iter()
        .map(|&t| {
            let mut qs = pool.available(Some(t), true);
            rng.shuffle(&mut qs);
            (t, qs)
        })
        .collect();

    let mut chosen: Vec<usize> = vec![0; by_topic.len()];
    let mut total = 0;
    let mut short_topics = Vec::new();

    for (i, (topic, qs)) in by_topic.iter().enumerate() {
        let take = qs.len().min(DIAGNOSTIC_MIN_PER_TOPIC);
        if take < DIAGNOSTIC_MIN_PER_TOPIC {
            short_topics.push(*topic);
        }
        let take = take.min(DIAGNOSTIC_SIZE - total);
        chosen[i] = take;
        total += take;
    }

    loop {
        let mut progressed = false;
        for (i, (_, qs)) in by_topic.iter().enumerate() {
            if total == DIAGNOSTIC_SIZE {
                break;
            }
            if chosen[i] < DIAGNOSTIC_MAX_PER_TOPIC && chosen[i] < qs.len() {
                chosen[i] += 1;
                total += 1;
                progressed = true;
            }
        }
        if !progressed || total == DIAGNOSTIC_SIZE {
            break;
        }
    }

    let mut picks: Vec<Pick> = by_topic
        .iter_mut()
        .enumerate()
        .flat_map(|(i, (_, qs))| {
            qs.iter()
                .take(chosen[i])
                .map(|c| Pick {
                    question_id: c.question_id,
                    topic_id: c.topic_id,
                    slot: Slot::Filler,
                })
                .collect::<Vec<_>>()
        })
        .collect();
    rng.shuffle(&mut picks);
    short_topics.sort();

    DiagnosticPlan { picks, short_topics }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::mastery::{TopicAttempt, compute};

    fn q(question_id: u64, topic_id: u64) -> Candidate {
        Candidate {
            question_id,
            topic_id,
            approved: true,
        }
    }

    /// `per_topic` questions for each topic: ids topic*100 + n.
    fn bank(topics: &[u64], per_topic: u64) -> Vec<Candidate> {
        topics
            .iter()
            .flat_map(|&t| (1..=per_topic).map(move |n| q(t * 100 + n, t)))
            .collect()
    }

    /// Attempts so that topic `t` has `correct` of `n` right.
    fn history(spec: &[(u64, usize, usize)]) -> Vec<TopicAttempt> {
        spec.iter()
            .flat_map(|&(t, c, n)| {
                (0..n).map(move |i| TopicAttempt {
                    topic_id: t,
                    correct: i < c,
                    at: i as i64,
                })
            })
            .collect()
    }

    fn round(cands: &[Candidate], mastery: &[TopicMastery], due: &[u64], recent: &[u64], seed: u64) -> Vec<Pick> {
        select_round(&RoundInput {
            candidates: cands,
            mastery,
            due_reviews: due,
            recent,
            seed,
        })
    }

    fn count(picks: &[Pick], slot: Slot) -> usize {
        picks.iter().filter(|p| p.slot == slot).count()
    }

    fn ids(picks: &[Pick]) -> Vec<u64> {
        picks.iter().map(|p| p.question_id).collect()
    }

    /// Topics 1..=6; 1 and 2 weak (20%, 40%), 3 mid, 4..6 strong.
    fn mastery6() -> Vec<TopicMastery> {
        compute(
            &[1, 2, 3, 4, 5, 6],
            &history(&[(1, 1, 5), (2, 2, 5), (3, 3, 5), (4, 5, 5), (5, 5, 5), (6, 4, 5)]),
        )
    }

    #[test]
    fn a_round_has_3_weak_1_review_1_strong() {
        let cands = bank(&[1, 2, 3, 4, 5, 6], 6);
        let picks = round(&cands, &mastery6(), &[505], &[], 1);
        assert_eq!(picks.len(), 5);
        assert_eq!(
            (
                count(&picks, Slot::Weak),
                count(&picks, Slot::Review),
                count(&picks, Slot::Strong)
            ),
            (3, 1, 1)
        );
    }

    #[test]
    fn weak_questions_come_from_the_weakest_topics_one_each() {
        let cands = bank(&[1, 2, 3, 4, 5, 6], 6);
        for seed in 0..20 {
            let picks = round(&cands, &mastery6(), &[], &[], seed);
            let mut weak: Vec<u64> = picks
                .iter()
                .filter(|p| p.slot == Slot::Weak)
                .map(|p| p.topic_id)
                .collect();
            weak.sort();
            assert_eq!(weak[..3], [1, 2, 3], "seed {seed}"); // 20%, 40%, 60%
        }
    }

    #[test]
    fn the_strong_question_comes_from_a_strong_topic_not_used_for_weak() {
        let cands = bank(&[1, 2, 3, 4, 5, 6], 6);
        for seed in 0..20 {
            let picks = round(&cands, &mastery6(), &[], &[], seed);
            let strong = picks.iter().find(|p| p.slot == Slot::Strong).unwrap();
            assert!(
                [4, 5].contains(&strong.topic_id),
                "seed {seed}: topic {}",
                strong.topic_id
            );
        }
    }

    #[test]
    fn the_due_review_is_used_when_it_is_approved_and_in_the_bank() {
        let cands = bank(&[1, 2, 3], 5);
        let picks = round(&cands, &mastery6(), &[203], &[], 9);
        assert!(picks.iter().any(|p| p.question_id == 203 && p.slot == Slot::Review));
    }

    #[test]
    fn the_most_urgent_usable_review_wins_and_unusable_ones_are_skipped() {
        let mut cands = bank(&[1, 2, 3], 5);
        cands.push(Candidate {
            question_id: 999,
            topic_id: 1,
            approved: false,
        }); // retired since
        let picks = round(&cands, &mastery6(), &[999, 888, 302], &[], 2);
        assert!(picks.iter().any(|p| p.question_id == 302 && p.slot == Slot::Review));
        assert!(!ids(&picks).contains(&999));
    }

    #[test]
    fn without_a_due_review_the_slot_goes_to_a_weak_topic() {
        let cands = bank(&[1, 2, 3, 4, 5, 6], 6);
        let picks = round(&cands, &mastery6(), &[], &[], 3);
        assert_eq!(picks.len(), 5);
        assert_eq!(
            (
                count(&picks, Slot::Weak),
                count(&picks, Slot::Review),
                count(&picks, Slot::Strong)
            ),
            (4, 0, 1)
        );
    }

    #[test]
    fn no_question_repeats_in_a_round() {
        let cands = bank(&[1, 2, 3, 4, 5, 6], 2);
        for seed in 0..50 {
            let picks = round(&cands, &mastery6(), &[101], &[], seed);
            let mut v = ids(&picks);
            v.sort();
            v.dedup();
            assert_eq!(v.len(), picks.len(), "seed {seed}");
        }
    }

    #[test]
    fn only_approved_questions_are_chosen() {
        let mut cands = bank(&[1, 2, 3], 2);
        for (i, c) in cands.iter_mut().enumerate() {
            c.approved = i % 2 == 0;
        }
        let approved: HashSet<u64> = cands.iter().filter(|c| c.approved).map(|c| c.question_id).collect();
        for seed in 0..30 {
            let picks = round(&cands, &mastery6(), &[], &[], seed);
            assert!(picks.iter().all(|p| approved.contains(&p.question_id)), "seed {seed}");
        }
    }

    #[test]
    fn fewer_than_5_approved_questions_gives_as_many_as_exist() {
        let cands = bank(&[1, 2], 1);
        let picks = round(&cands, &mastery6(), &[], &[], 1);
        assert_eq!(picks.len(), 2);
        assert!(round(&[], &mastery6(), &[], &[], 1).is_empty());
    }

    #[test]
    fn recent_questions_are_avoided_while_fresh_ones_exist() {
        let cands = bank(&[1, 2, 3, 4], 3); // 12 questions
        let recent: Vec<u64> = vec![101, 102, 201, 202, 301, 302, 401];
        for seed in 0..30 {
            let picks = round(&cands, &mastery6(), &[], &recent, seed);
            assert!(ids(&picks).iter().all(|id| !recent.contains(id)), "seed {seed}");
        }
    }

    #[test]
    fn recent_questions_are_used_as_a_last_resort_to_fill_the_round() {
        let cands = bank(&[1], 5);
        let recent: Vec<u64> = vec![101, 102, 103, 104, 105];
        let picks = round(&cands, &mastery6(), &[], &recent, 1);
        assert_eq!(picks.len(), 5);
    }

    #[test]
    fn a_due_review_may_be_a_recent_question() {
        let cands = bank(&[1, 2, 3, 4], 3);
        let picks = round(&cands, &mastery6(), &[101], &[101], 4);
        assert!(picks.iter().any(|p| p.question_id == 101 && p.slot == Slot::Review));
    }

    #[test]
    fn when_weak_topics_have_no_fresh_questions_other_topics_fill_the_slots() {
        // Weak topics 1 and 2 have one question each; the rest must come from elsewhere.
        let mut cands = bank(&[1, 2], 1);
        cands.extend(bank(&[3, 4, 5, 6], 4));
        let picks = round(&cands, &mastery6(), &[], &[], 5);
        assert_eq!(picks.len(), 5);
    }

    #[test]
    fn before_any_measurement_questions_still_come_from_all_over() {
        let m = compute(&[1, 2, 3, 4], &[]); // nothing measured
        let cands = bank(&[1, 2, 3, 4], 5);
        let picks = round(&cands, &m, &[], &[], 8);
        assert_eq!(picks.len(), 5);
        let topics: HashSet<u64> = picks.iter().map(|p| p.topic_id).collect();
        assert!(topics.len() >= 3);
    }

    #[test]
    fn the_same_seed_gives_the_same_round_and_other_seeds_can_differ() {
        let cands = bank(&[1, 2, 3, 4, 5, 6], 8);
        let a = round(&cands, &mastery6(), &[101], &[], 42);
        let b = round(&cands, &mastery6(), &[101], &[], 42);
        assert_eq!(a, b);
        assert!((0..20).any(|s| round(&cands, &mastery6(), &[101], &[], s) != a));
    }

    // ---- diagnostic ----

    const TOPICS12: [u64; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

    fn per_topic(plan: &DiagnosticPlan) -> Vec<usize> {
        TOPICS12
            .iter()
            .map(|t| plan.picks.iter().filter(|p| p.topic_id == *t).count())
            .collect()
    }

    #[test]
    fn the_diagnostic_has_30_questions_2_to_4_per_topic_from_every_topic() {
        let cands = bank(&TOPICS12, 6);
        for seed in 0..20 {
            let plan = select_diagnostic(&TOPICS12, &cands, seed);
            assert_eq!(plan.picks.len(), 30, "seed {seed}");
            assert!(plan.short_topics.is_empty());
            let counts = per_topic(&plan);
            assert!(counts.iter().all(|c| (2..=4).contains(c)), "seed {seed}: {counts:?}");
            let mut v = ids(&plan.picks);
            v.sort();
            v.dedup();
            assert_eq!(v.len(), 30);
        }
    }

    #[test]
    fn a_topic_with_too_few_questions_is_reported_and_the_others_make_up_the_difference() {
        let mut cands = bank(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 6);
        cands.push(q(1101, 11)); // only one in topic 11, none in topic 12
        let plan = select_diagnostic(&TOPICS12, &cands, 3);
        assert_eq!(plan.short_topics, vec![11, 12]);
        assert_eq!(plan.picks.len(), 30);
        let counts = per_topic(&plan);
        assert_eq!(counts[10], 1);
        assert_eq!(counts[11], 0);
        assert!(counts.iter().all(|c| *c <= 4));
    }

    #[test]
    fn a_small_bank_gives_a_shorter_diagnostic() {
        let cands = bank(&TOPICS12, 2); // 24 questions
        let plan = select_diagnostic(&TOPICS12, &cands, 1);
        assert_eq!(plan.picks.len(), 24);
        assert!(plan.short_topics.is_empty());
    }

    #[test]
    fn diagnostic_ignores_unapproved_questions() {
        let mut cands = bank(&TOPICS12, 3);
        cands.iter_mut().for_each(|c| c.approved = c.question_id % 2 == 0);
        let plan = select_diagnostic(&TOPICS12, &cands, 1);
        assert!(plan.picks.iter().all(|p| p.question_id % 2 == 0));
    }

    #[test]
    fn diagnostic_is_reproducible_per_seed() {
        let cands = bank(&TOPICS12, 6);
        assert_eq!(
            select_diagnostic(&TOPICS12, &cands, 5),
            select_diagnostic(&TOPICS12, &cands, 5)
        );
    }
}
