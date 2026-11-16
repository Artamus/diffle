# TODO (or issues)

1. For reindented blocks (when not using the layout ignoring mode) most of the block shows as removed and added, because imara-diff histogram just matches lines that way (matches rarest common lines, which can mean matching empty lines even if they are the wrong match).
    Interestingly enough, jj avoids this failure mode by doing matching a bit closer to the patience diff algorithm (requiring the same count on both sides).
    It seems there's 3 main ways to approach this:
    - pre-/post-process imara's result;
    - write our own matcher based on jujutsu's rule (and maybe require minimum length for matching).
    - not handle it at all for now and just rely on the whitespace ignoring mode for these cases.

    The changes on top of imara would look something like this:
    1. Use IgnoreLayoutLines to intern the text and match up lines, this would hopefully give better matching, as lines that had their indentation changed can now still match up.
    2. Merge "weak anchors" between line edits. We'd check the text between two imara hunks (or edit blocks), if the unchanged parts are weak (closing parens, empty lines), we can extend the last edit by these and "merge" edits.

2. The matching order for move detection is loose right now, it follows the before order from edits. This should be tested against a real dataset to figure out which orderings might work best in the real world.
