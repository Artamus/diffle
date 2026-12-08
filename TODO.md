# TODO (or issues)

1. The current line matcher is imara's histogram with the indent heuristic and weak-anchor-merge. It still has some problems compared to jujutsu's custom histogram algorithm - it picks anchors by rarity in the before file, even useless things like empty lines or braces. We should experiment with jujutsu's matcher instead and see if we can get a better match:
    - Anchor on lines that occur equally often on both sides, lowest count first. Keep the longest run that stays in order, then repeat inside every gap.
    - Apply the indent heuristic to that.
    - Compare to current with weak anchor merging and without.

2. The matching order for move detection is loose right now, it follows the before order from edits. This should be tested against a real dataset to figure out which orderings might work best in the real world.
