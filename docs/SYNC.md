# Taking over a version of Smooth

Ailune is made from [Smooth](https://github.com/fursonek/smooth) and takes over each of its versions. Taking one over is more
than a merge that compiles: Ailune must not end up with two ways to do one thing.

## Once on each computer

```
git remote add upstream https://github.com/fursonek/smooth.git
git remote set-url --push upstream no-push
git config remote.upstream.tagOpt --no-tags
git config rerere.enabled true
```

The `v…` tags are those of Smooth and carry its release workflow, so they are not fetched: a `git push --tags` would publish
Smooth from this repository. On GitHub, watch `fursonek/smooth` for releases (*Watch → Custom → Releases*).

## The merge

One branch and one pull request for each version, never a version still in the making.

```
git switch main && git pull
git switch -c sync/smooth-x.y.z
git fetch upstream refs/tags/vx.y.z
git merge FETCH_HEAD
```

Merge the pull request with a merge commit, never squashed or rebased, or the next version conflicts with everything again.

## What is new

List every new thing and every changed behaviour, from the section of the version in [CHANGELOG.md](../CHANGELOG.md) **and**
from the diff: not everything is in the notes. New settings in `config.rs`, new islands, tiles and keys, new files in
`platform` and new addresses in the code are the places to look.

## Compare by need

For each entry, ask what need it answers, then look for that need in [FEATURES.md](FEATURES.md). A different name proves
nothing. It is close to something we have if it shows the same information, does the same action, uses the same gesture or
reads the same source.

| It is | Then |
|---|---|
| new | take it, and add it to the list |
| the same as ours | keep one, and remove the other with its code and texts |
| close to ours | merge the two into one way, or say why both stay |
| better than ours | replace ours |
| against our choices | leave it out |

Write the decision for every entry in the pull request. A setting that goes away must not take what the user chose with it:
read the old key and carry it over.

## Check

- [ ] No new setting, key in `config.toml`, island, tile or shortcut collides with one of ours.
- [ ] No code, text or fix is left that is now there twice or serves nothing.
- [ ] No new "Smooth" name or link where ours belongs. Updates still come from `SoliraZ/Ailune` (`core/release.rs`).
- [ ] What both programs share still works side by side: `Smooth.Tasks`, `SmoothTasks` and `Smooth.Clear` on the taskbar, the
      note of the taskbar state, the status line of Claude Code. New names for windows, mutexes, files and registry keys are
      our own, unless the two must recognise each other by them.
- [ ] Release workflow, CI and `deny.toml` still say what they said, and the job names match the protection of `main`.
- [ ] New network addresses, data kept, dependencies and licences are looked at, and [PRIVACY.md](PRIVACY.md), the README and its licences say so.
- [ ] New views look like Ailune, on all four edges.
- [ ] `cargo fmt --all`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`, `cargo deny check` (or in CI).
- [ ] `--render` for the views that changed; `--try`; the taskbar comes back after `taskkill /F`.
- [ ] Size of the program, memory and processor at rest have not grown without reason.
- [ ] FEATURES.md says what is true now.

A review comes before the pull request, as for any change to code.
