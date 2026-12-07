# TODO (or issues)

1. While the diffing is close to jujutsu even with postprocessing imara's histogram, it still comes with some of histogram flaws, such as picking some bad anchors (rarest in the before file, even if its an empty line or closing brace).
Merging weak anchors helps with it a bit, but the core alignment is still done using bad anchors.
A potential solution to that is to write a custom algorithm from scratch:
similarly to jujutsu have heuristics on what is allowed to be an anchoring line, pick the most trustworthy anchors first and let less trustworth ones follow their neighbours.
Steps 1 and 2 are what jujutsu does and what I preferred in blind tests. Steps 3 and 4 are untested ideas:
    1. Sort lines into strong and weak up front (strong means long enough to recognise uniquely and occurs equally often on both sides).
    2. Anchor on strong lines only, rarest first.
    3. When a piece has no strong lines, look for the longest run of matching lines instead. Jujutsu gives up at that point, but we could use Myers there: in lists of similar lines its longest match is better than jujutsu's. It should run without imara's pruning of frequent lines, which makes it stitch repeated lines across unrelated blocks.
    Accept the result only if it does not cut the stretch into more alternating removed/added fragments than a plain replacement would; a first try without this guard did worse than the current code.
    4. Let weak lines join a match, but not start one. A blank line or brace is matched only when it sits next to an already matched line (or when matching it turns an edit into a pure deletion or addition).

    The goal is a diff where no weak lines are kept as anchors between changes, changes stay one-sided where possible, and content lines are matched to correct counterparts.

2. The matching order for move detection is loose right now, it follows the before order from edits. This should be tested against a real dataset to figure out which orderings might work best in the real world.
