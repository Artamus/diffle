# diffle

Diffle is a code diffing library that combines some ideas from jujutsu and Gerrit for maximum usability in coding forges.

It does:
- word-level diffing (with chaff cleanup from diff-match-patch);
- move detection (also across files);
- move-aware word-level diffing;
- a whitespace ignoring mode for line matching;
- a staged API to be able to parallelize some steps.

Planned future features:
- annotation reanchoring (e.g. for comment threads).

# Why

Most interesting tools for diffing are part of binary tools (e.g. `difftastic`, `omnidiff`, `jj`s own diff), which makes it harder to include in your own tool. My goal was to create a diffing library that is first and foremost just that - a library (it does come with a tiny CLI renderer, though).

The goal is to also improve upon the API in a way that interested parties wanting to show diffs have to build very little in order to make it work, so that code review would no longer involve mismatched Myers diffs.

Part of that goal also means that some options might be removed as time goes on, e.g. move detection is nice, but it remains to be seen if it can be made visually clear. Whitespace options are likely to stay, but it seems that tree-sitter based methods are better for ignoring whitespace changes, since simply dedenting a block in Python should be highlighted (a forge can make that decision per language, or let the users make it, too).

# How

In general, this library uses `imara-diff` to provide the tools to do line matching and word diffing within changed lines (although there are some experiments planned to have a custom histogram algorithm).

The whole pipeline matches lines, then detects cross-file moves and then refines non-move edits into word diffs.

## License

Licensed under either of Apache-2.0 or MIT license, at your option.
This project depends heavily on `imara-diff`, which is Apache 2.0 licensed, though.
