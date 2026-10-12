# Content review brief

You are an independent code reviewer. This Slay the Spire 2 clone was ported class by class from
decompiled C# to Rust; your job is to find classes whose Rust port does NOT behave like the C#.

**Read-only.** Do not modify any file except creating your report
`port/review/content-<package>.md`. You may run one specific existing test
(`CARGO_BUILD_JOBS=3 cargo test -p sts2 --test pkg_<package with _> -- <filter>` from `game/`) to
confirm a behaviour; no long runs, no edits.

**Files.** From `game/`:
`python3 -c "import sys;sys.path.insert(0,'tools');import portlib;print('\n'.join(portlib.package_files('<package>')))"`.
Every file starts with the original C# class as `//` comments, followed by the Rust port.

**Method.** Read `port/BRIEF.md` first (the porting rules: what was deliberately stripped — VFX,
SFX, animation, hover tips — and how C# constructs map to the engine API). Then review EVERY file:
compare the Rust body with the C# above it, statement by statement. When a port calls an engine
function whose behaviour matters, read it in `crates/sts2-core/src/` instead of assuming. When the
C# calls something not shown (base class, command, another model), read it in
`/home/cmcarrico/Source/sts2rl/.reference/src/` (helper: `tools/cs <path-under-src>`). Static
numbers come from generated tables; check them against the C# constructor, `CanonicalVars`,
keywords and `OnUpgrade` with e.g.
`grep -n "id: CardId::<Name>," crates/sts2-core/src/gen/cards.rs | cut -c1-900`
(`tables.rs` for powers/relics/potions/monsters/encounters). Never dump generated files whole.

**Look for.** Wrong numbers or upgrade effects; missing or extra statements; wrong order of
effects; wrong guards (owner/side/target checks, `IsOverOrEnding`-style early returns, null checks
that became always true/false); hooks written outside the `hooks! { }` block (never called) or
under the wrong hook; a C# override the port lacks without being presentation-only; wrong RNG
stream, number of draws or draw order, or a missing "unused" draw; wrong selection bounds
(min/max/cancelable) or candidate filter; per-instance state not reset/copied where the C# does
(combat start/end, clone, upgrade/downgrade, deck-version write-through); decimal vs integer
truncation points; power stacking/instancing; target or playability overrides; and whatever is
specific to the package (noted in your task).

Afterwards read `port/notes/<package>.md`: it lists what the porter was unsure about. Verify each
item against the C# and give a verdict. Notes and `port/core_requests/` may be stale; the code is
what counts.

**Do not report** style, missing presentation, multiplayer-only behaviour, run-history
bookkeeping, or differences you cannot make concrete.

**Each finding:** file, C# lines, Rust lines, a specific game situation in which they differ and
what each side does; severity HIGH (wrong in normal play), MEDIUM (only in specific combinations),
LOW (edge case or unreachable today); and CERTAIN or NEEDS-CHECK.

**Report file:** findings sorted by severity; then files reviewed with no finding; then verdicts on
the porter's unsure items. **Return** a concise summary: files reviewed, findings one line each,
anything you could not review.
