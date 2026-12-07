# What makes a good diff

Having compared the output of Myers diff, jj diff, and imara's histogram, here is a list of "insights" I saw or that came from the preferences from rating.

1. Lines that carry no information should generally not split a change in two.
Blank lines, closing braces, the keyword `in` in OCaml.
It makes the diff read a bit more "coherently", without the added distraction of seeing if the match is correct.

2. Repeated lines should not be anchors.
Empty lines and closing braces are already horrible anchors.
Lines that are text, but very repetitive in the programming language are also fairly bad anchors.
Stuff like `return`, `[@@deriving show, eq]`, `if err != nil` etc.

3. Being able to show a change as only deletions or only additions is really good.
It allows usage of the unified/inline view, which is a lot less cluttered than split view.
This also means its worth marking an uninformative line as context (anchor) when it gives us the ability to have an only-removed or only-added diff.

4. A few long runs generally beat many short alternating ones.
Even if the alternating ones are altogether a smaller diff.
In most cases, a long block of removed and then a long block of added is much easier to read than the confetti.
Sometimes it is even better to read an unaligned diff that is long, than a changing diff that is really well anchored.
Long runs must not actually swallow real unchanged content, though, that reduces readability (e.g. if you have a list of commands, and one of them is `cd ..`, then you must anchor on that).

5. Good alignment is king (duh).
Between two diff algorithms, the one that actually marks changes the same way the developer thought of them is best.
This means that when changing code like long switch lists, a real change can come from the way the matching is done and a diff that is technically longer might be much better.

6. For split view, it doesn't really matter if a blank line is context or not, as long as the alignment is good.
Sort of falls out of the previous points as well, but worth highlighting extra.

7. Counting alternations is a good way to optimise for long runs.

