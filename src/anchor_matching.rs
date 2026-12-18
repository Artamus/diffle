use std::mem::swap;

use crate::{LineRange, Text, words::Words};

pub fn find_matching_line(anchor_line: &str, after: &Text, candidates: LineRange) -> Option<u32> {
    let anchor_line = anchor_line.trim();
    let alphanumeric_count = anchor_line
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(8)
        .count();

    if alphanumeric_count < 6 {
        return None;
    }

    let mut exact_match: Option<u32> = None;
    for after_line in candidates {
        if after.line(after_line).trim() == anchor_line {
            match exact_match {
                None => exact_match = Some(after_line),
                // Multiple matches resolve to none found.
                Some(_) => return None,
            }
        }
    }
    if exact_match.is_some() {
        return exact_match;
    }

    if alphanumeric_count < 8 {
        return None;
    }

    let anchor_tokens: Vec<&str> = Words(anchor_line)
        .filter(|token| !token.trim().is_empty())
        .collect();

    let anchor_chars: Vec<char> = anchor_line.chars().collect();

    let mut best: Option<LineCandidate> = None;
    let mut runner_up: Option<LineCandidate> = None;

    for candidate_line in candidates {
        let after_line = after.line(candidate_line).trim();
        let candidate_tokens: Vec<&str> = Words(after_line)
            .filter(|token| !token.trim().is_empty())
            .collect();

        let distance = edit_distance(&anchor_tokens, &candidate_tokens);
        let max_token_count = anchor_tokens.len().max(candidate_tokens.len());
        let candidate = LineCandidate {
            line: candidate_line,
            distance,
            max_token_count,
        };
        if 10 * distance > 3 * max_token_count {
            // Reject with token similarity/overlap < 0.7.
            continue;
        }

        let candidate_chars: Vec<char> = after_line.chars().collect();
        let c = edit_distance(&anchor_chars, &candidate_chars);
        let max_character_count = anchor_chars.len().max(candidate_chars.len());
        if 10 * c > 3 * max_character_count {
            // Reject with character similarity/overlap < 0.7.
            continue;
        }

        if best.is_none_or(|current| candidate.is_more_similar_than(&current)) {
            runner_up = best;
            best = Some(candidate);
        } else if runner_up.is_none_or(|current| candidate.is_more_similar_than(&current)) {
            runner_up = Some(candidate);
        };
    }

    let best = best?;
    if 5 * best.distance > best.max_token_count {
        return None;
    }

    if !runner_up.is_some() {
        return Some(best.line);
    }
    let runner_up = runner_up.unwrap();

    let best_scaled = best.distance * runner_up.max_token_count;
    let runner_up_scaled = runner_up.distance * best.max_token_count;
    if 10 * (runner_up_scaled - best_scaled) >= best.max_token_count * runner_up.max_token_count {
        return Some(best.line);
    }

    None
}

#[derive(Clone, Copy)]
struct LineCandidate {
    line: u32,
    distance: usize,
    max_token_count: usize,
}
impl LineCandidate {
    fn is_more_similar_than(&self, other: &Self) -> bool {
        self.distance * other.max_token_count < other.distance * self.max_token_count
    }
}

fn edit_distance<T: PartialEq>(before: &[T], after: &[T]) -> usize {
    let mut previous: Vec<usize> = (0..=after.len()).collect();
    let mut current = vec![0; after.len() + 1];

    for (i, before_token) in before.iter().enumerate() {
        current[0] = i + 1;
        for (j, after_token) in after.iter().enumerate() {
            let deletion_cost = previous[j + 1] + 1;
            let insertion_cost = current[j] + 1;

            let tokens_match = before_token == after_token;
            let substitution_cost = previous[j] + if tokens_match { 0 } else { 1 };

            current[j + 1] = deletion_cost.min(insertion_cost).min(substitution_cost);
        }

        swap(&mut previous, &mut current);
    }

    previous[after.len()]
}
