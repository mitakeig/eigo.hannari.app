//! Machine checks of the content rules (spec §7). Warnings only: a person makes the final call.
//!
//! These are cheap heuristics and will have false alarms. They exist so that a tired reviewer is
//! reminded to look at: made-up names without a source, long quotations (possible lyrics), and
//! topics the project does not use (rumors, dating, health, scandals).

use std::collections::HashSet;

use super::{ValidQuestion, Warning};

/// Words that suggest a topic the project avoids. Whole words, any case.
const AVOIDED_WORDS: &[&str] = &[
    "dating",
    "girlfriend",
    "boyfriend",
    "rumor",
    "rumors",
    "rumour",
    "rumours",
    "scandal",
    "scandals",
    "affair",
    "divorce",
    "arrested",
    "arrest",
    "lawsuit",
    "sued",
    "disease",
    "illness",
    "cancer",
    "hospital",
    "surgery",
    "diet",
    "suicide",
    "depression",
    "pregnant",
    "pregnancy",
    "overdose",
];

/// Capitalised words that are normal English, not names.
const CAPITALISED_OK: &[&str] = &[
    "I",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A quotation of at least this many words is flagged (lyrics, copied text).
const LONG_QUOTE_WORDS: usize = 10;

pub fn warnings(questions: &[ValidQuestion]) -> Vec<Warning> {
    let mut out = Vec::new();
    let mut stems: HashSet<String> = HashSet::new();

    for q in questions {
        let mut warn = |message: String| {
            out.push(Warning {
                question: q.external_id.clone(),
                message,
            })
        };

        if q.source_url.is_none()
            && let Some(word) = proper_noun_like(&q.stem)
        {
            warn(format!(
                "contains the capitalised word “{word}” but has no source URL. Use “the singer” / “our favorite group”, or add a source link."
            ));
        }
        for (field, value) in [("stem", &q.stem), ("explanation", &q.explanation)] {
            if let Some(quote) = long_quote(value) {
                warn(format!(
                    "the {field} has a long quotation (“{}…”). Do not copy lyrics, articles or posts; write an original sentence.",
                    quote.split_whitespace().take(5).collect::<Vec<_>>().join(" ")
                ));
            }
        }
        for (field, value) in [("stem", &q.stem), ("explanation", &q.explanation)] {
            if let Some(word) = avoided_word(value) {
                warn(format!(
                    "the {field} contains “{word}”, a topic this app avoids (rumors, dating, health, scandals). Check it."
                ));
            }
        }
        if !stems.insert(q.stem.to_lowercase()) {
            warn("has the same sentence as an earlier question in this file.".into());
        }
    }
    out
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
}

fn avoided_word(text: &str) -> Option<String> {
    words(text)
        .map(str::to_lowercase)
        .find(|w| AVOIDED_WORDS.contains(&w.as_str()))
}

/// Joiners inside a title such as "Artist of the Year".
const TITLE_JOINERS: &[&str] = &["of", "the", "and", "for"];

/// A capitalised word that is not the first word of a sentence, not an ordinary capitalised word,
/// and not part of a title phrase joined by "of / the / and / for" (such as "Artist of the Year").
fn proper_noun_like(stem: &str) -> Option<String> {
    // (word, starts a sentence)
    let mut tokens: Vec<(String, bool)> = Vec::new();
    let mut word = String::new();
    let mut sentence_start = true;
    let mut push = |word: &mut String, sentence_start: &mut bool| {
        if !word.is_empty() {
            tokens.push((std::mem::take(word), *sentence_start));
            *sentence_start = false;
        }
    };
    for c in stem.chars() {
        if c.is_alphanumeric() || c == '\'' || c == '_' {
            word.push(c);
        } else {
            push(&mut word, &mut sentence_start);
            if matches!(c, '.' | '!' | '?') {
                sentence_start = true;
            }
        }
    }
    push(&mut word, &mut sentence_start);

    let capitalised = |i: usize| {
        let w = &tokens[i].0;
        w.chars().next().is_some_and(char::is_uppercase) && !w.starts_with('_')
    };
    // Is there a capitalised word next to `i`, looking past title joiners, in direction `step`?
    let linked = |i: usize, forward: bool| {
        let mut j = i as isize;
        let mut passed_joiner = false;
        loop {
            j += if forward { 1 } else { -1 };
            if j < 0 || j as usize >= tokens.len() {
                return false;
            }
            let t = &tokens[j as usize].0;
            if TITLE_JOINERS.contains(&t.to_lowercase().as_str()) && !capitalised(j as usize) {
                passed_joiner = true;
                continue;
            }
            return passed_joiner && capitalised(j as usize);
        }
    };

    (0..tokens.len())
        .filter(|&i| !tokens[i].1 && capitalised(i) && !CAPITALISED_OK.contains(&tokens[i].0.as_str()))
        .find(|&i| !linked(i, true) && !linked(i, false))
        .map(|i| tokens[i].0.clone())
}

/// The first quotation (straight or curly double quotes) with at least `LONG_QUOTE_WORDS` words.
fn long_quote(text: &str) -> Option<String> {
    let mut inside = false;
    let mut current = String::new();
    for c in text.chars() {
        match c {
            '"' | '“' | '”' => {
                if inside {
                    if current.split_whitespace().count() >= LONG_QUOTE_WORDS {
                        return Some(current);
                    }
                    current.clear();
                }
                inside = !inside;
            }
            _ if inside => current.push(c),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(id: &str, stem: &str, explanation: &str, source: Option<&str>) -> ValidQuestion {
        ValidQuestion {
            external_id: id.into(),
            topic: "Tenses".into(),
            level: "Eiken Pre-2".into(),
            theme: None,
            stem: stem.into(),
            options: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            answer_index: 0,
            explanation: explanation.into(),
            source_url: source.map(str::to_string),
        }
    }

    fn messages(qs: &[ValidQuestion]) -> Vec<String> {
        warnings(qs)
            .into_iter()
            .map(|w| format!("{}: {}", w.question, w.message))
            .collect()
    }

    #[test]
    fn a_plain_sentence_has_no_warning() {
        assert!(
            warnings(&[q(
                "q1",
                "Our favorite group ____ named Artist of the Year.",
                "Passive voice.",
                None
            )])
            .is_empty()
        );
    }

    #[test]
    fn a_name_without_a_source_is_flagged_and_with_a_source_is_not() {
        let stem = "Yesterday Minho ____ a new song.";
        assert!(messages(&[q("q1", stem, "Past simple.", None)])[0].contains("Minho"));
        assert!(warnings(&[q("q1", stem, "Past simple.", Some("https://example.com/news"))]).is_empty());
    }

    #[test]
    fn the_first_word_a_day_a_month_and_the_pronoun_i_are_not_names() {
        let stem = "On Monday in March, I ____ a song. Then she ____ it.";
        assert!(warnings(&[q("q1", stem, "x", None)]).is_empty());
    }

    #[test]
    fn a_capitalised_word_after_a_sentence_end_is_not_a_name() {
        assert!(warnings(&[q("q1", "It rained. Then we ____ home.", "x", None)]).is_empty());
    }

    #[test]
    fn a_long_quotation_is_flagged_and_a_short_one_is_not() {
        let long = "The line “we are going to dance all night under the bright shining stars together” ends with ____.";
        assert!(messages(&[q("q1", long, "x", None)])[0].contains("long quotation"));
        assert!(warnings(&[q("q1", "She said \"go home\" and ____ left.", "x", None)]).is_empty());
    }

    #[test]
    fn avoided_topics_are_flagged_in_stem_and_explanation() {
        let m = messages(&[
            q("q1", "The rumor ____ spread quickly.", "x", None),
            q("q2", "He ____ home.", "He went to the hospital.", None),
        ]);
        assert!(m.iter().any(|x| x.starts_with("q1") && x.contains("rumor")));
        assert!(m.iter().any(|x| x.starts_with("q2") && x.contains("hospital")));
    }

    #[test]
    fn avoided_words_must_match_whole_words() {
        assert!(warnings(&[q("q1", "The diary ____ lost; the dieting plan is fine.", "x", None)]).is_empty());
    }

    #[test]
    fn the_same_sentence_twice_is_flagged_on_the_second() {
        let m = messages(&[q("q1", "We ____ home.", "x", None), q("q2", "we ____ home.", "y", None)]);
        assert_eq!(m.len(), 1);
        assert!(m[0].starts_with("q2"));
    }
}
