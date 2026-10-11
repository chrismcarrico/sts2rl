# Core requests: defect

Each blocked file carries `// BLOCKED(core): <id>` at the missing spot.

## 1. `genetic-algorithm-block-base` — blocks `GeneticAlgorithm` (card)

C#: `private int _currentBlock = 1;` and `CanonicalVars => [ new BlockVar(CurrentBlock, ValueProp.Move), new IntVar("Increase", 3m) ]`.
The canonical Block value is the field initialiser, 1. The generated table (`sts2-core/src/gen/cards.rs`,
`CardId::GeneticAlgorithm`) has `Var::Block` base `0`, presumably because the generator could not evaluate the
`CurrentBlock` property.

Wanted: the table row's `Var::Block` base to be `1` (a one-entry override in `tools/gen.py`; any other card whose
var base is a property/field rather than a literal deserves the same check).

Current behaviour: a Genetic Algorithm that has never been played grants 0 block instead of 1. From the first
`UpdateBlock()` on (after its first play, on its deck copy, after a downgrade) the value is `1 + IncreasedBlock`
exactly as in C#. Once the base is fixed the file only needs `fn ported` removed and line 1 set to `done`; the test
`genetic_algorithm_grows_itself_and_its_deck_copy` should then also assert `block == 1` after the first play.

Not done as a workaround on purpose: setting the var in `after_created` would produce the right number, but the
C# has no `AfterCreated` override and the brief asks for table fixes to go through the core.
