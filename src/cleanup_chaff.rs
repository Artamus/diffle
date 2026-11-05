use std::cmp::max;

use crate::Token;

/// Merges semantic chaff: an uynchanged piece no longer than the change on
/// each side of it is considered a coincidental match and is therefore merged.
/// Follows the chaff rule of diff-match-patch `diff_cleanupSemantic`,
/// described in Neil Fraser's "Diff Strategies" (<https://neil.fraser.name/writing/diff/>)
pub fn cleanup_chaff(before: &str, tokens: Vec<Token>) -> Vec<Token> {
    if tokens.len() < 3 {
        return tokens;
    }

    // Loop over tokens, look at combinations of Novel-Unchanged-Novel.
    let mut output: Vec<Token> = Vec::with_capacity(tokens.len());
    for token in tokens {
        output.push(token);

        while let [
            ..,
            Token::Novel {
                before: a_before,
                after: a_after,
            },
            Token::Unchanged { before: u, .. },
            Token::Novel {
                before: b_before,
                after: b_after,
            },
        ] = output.as_slice()
        {
            let a_len = max(a_before.len(), a_after.len());
            let b_len = max(b_before.len(), b_after.len());
            let is_chaff = u.len() <= a_len && u.len() <= b_len && !before[*u].contains('\n');

            if is_chaff {
                let merged_novel = Token::Novel {
                    before: (a_before.start..b_before.end).into(),
                    after: (a_after.start..b_after.end).into(),
                };
                output.truncate(output.len() - 3);
                output.push(merged_novel);
            } else {
                break;
            }
        }
    }

    output
}
