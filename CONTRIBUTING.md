# Contributing to Dewit

## Licence

Dewit is licensed under the Apache License, Version 2.0. See `LICENSE`.

Contributions are accepted under the same licence. Inbound equals outbound,
and there is no CLA.

## Sign your commits

Every commit must carry a Developer Certificate of Origin sign-off. The full
text is in `DCO`. By signing off you certify that you wrote the contribution,
or that you have the right to submit it under Apache 2.0.

Sign off by committing with `-s`:

```
git commit -s -m "Your message"
```

That appends a line in this form:

```
Signed-off-by: Your Name <your.email@example.com>
```

The name and email must be real and must match your committer identity. Set
them once with:

```
git config user.name "Your Name"
git config user.email "your.email@example.com"
```

This repository ships a hook that rejects a commit with no sign-off. Enable it
once per clone:

```
git config core.hooksPath .githooks
```

A commit without a sign-off will not be merged. To fix the most recent one:

```
git commit --amend -s --no-edit
```

For a series, rebase with `git rebase --signoff <base>`.

## Licence headers

There are none, and none are needed. The `LICENSE` and `NOTICE` files at the
repository root license the whole tree. Apache 2.0 does not require a per-file
header; the block in its appendix is a recommendation.

Do not add a copyright line to source files either. Authorship is recorded in
the git history.

Do not add `Co-authored-by` trailers for tooling. If a change was produced with
the help of a tool, the sign-off is still yours: a tool cannot certify the
origin of a contribution.
