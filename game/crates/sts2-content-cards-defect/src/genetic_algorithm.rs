// PORT-STATUS: blocked
//! `GeneticAlgorithm` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GeneticAlgorithm.cs`
//
// Other overrides: GainsBlock, CanonicalKeywords, OnPlay, OnUpgrade, AfterDowngraded
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GeneticAlgorithm : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private int _currentBlock = 1;
//     private int _increasedBlock;
//     public override bool GainsBlock => true;
//     [SavedProperty]
//     public int CurrentBlock
//     {
//         get
//         {
//             return _currentBlock;
//         }
//         set
//         {
//             AssertMutable();
//             _currentBlock = value;
//             DynamicVars.Block.BaseValue = _currentBlock;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(CurrentBlock, ValueProp.Move),
//         new IntVar("Increase", 3m)
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     [SavedProperty]
//     public int IncreasedBlock
//     {
//         get
//         {
//             return _increasedBlock;
//         }
//         set
//         {
//             AssertMutable();
//             _increasedBlock = value;
//         }
//     }
//     public GeneticAlgorithm()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         int intValue = DynamicVars["Increase"].IntValue;
//         BuffFromPlay(intValue);
//         (DeckVersion as GeneticAlgorithm)?.BuffFromPlay(intValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Increase"].UpgradeValueBy(1m);
//     }
//     protected override void AfterDowngraded()
//     {
//         UpdateBlock();
//     }
//     private void BuffFromPlay(int extraBlock)
//     {
//         IncreasedBlock += extraBlock;
//         UpdateBlock();
//     }
//     private void UpdateBlock()
//     {
//         CurrentBlock = 1 + IncreasedBlock;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GeneticAlgorithm;

/// `IncreasedBlock` (`[SavedProperty]`). `CurrentBlock` is always `1 + IncreasedBlock` and is mirrored in the Block var.
const INCREASED_BLOCK: usize = 0;

/// `UpdateBlock()`: `CurrentBlock = 1 + IncreasedBlock` (the setter writes `DynamicVars.Block.BaseValue`).
fn update_block(g: &mut Game, c: CardUid) {
    let current_block = 1 + g.card(c).state[INCREASED_BLOCK];
    g.card_mut(c).set_var(Var::Block, Dec::from_i32(current_block));
}

/// `BuffFromPlay(extraBlock)`
fn buff_from_play(g: &mut Game, c: CardUid, extra_block: i32) {
    g.card_mut(c).state[INCREASED_BLOCK] += extra_block;
    update_block(g, c);
}

impl Hooks<CardUid> for GeneticAlgorithm {}

impl CardBehavior for GeneticAlgorithm {
    // BLOCKED(core): genetic-algorithm-block-base. The C# var is `new BlockVar(CurrentBlock, ..)` with
    // `_currentBlock = 1`, but the generated card table has `Block` base 0, so a card that has never been
    // played grants 0 block instead of 1. Everything after the first `UpdateBlock()` is exact.
    fn ported(&self) -> bool {
        false
    }

    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.player_creature(), me, Var::Block, Some(play))?;
        let int_value = cx.card(me).var_int(Var::Increase);
        buff_from_play(cx.g, me, int_value);
        // `(DeckVersion as GeneticAlgorithm)?.BuffFromPlay(intValue)`
        if let Some(deck) = cx.card(me).deck_version {
            if cx.card(deck).id == CardId::GeneticAlgorithm {
                buff_from_play(cx.g, deck, int_value);
            }
        }
        Ok(())
    }

    fn after_downgraded(&self, g: &mut Game, me: CardUid) {
        update_block(g, me);
    }
}
