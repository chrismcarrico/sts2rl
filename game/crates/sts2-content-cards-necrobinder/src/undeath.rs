// PORT-STATUS: stub
//! `Undeath` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Undeath.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Undeath : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Move));
//     public Undeath()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         CardModel card = CreateClone();
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, Owner), 2.2f);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Undeath;

impl Hooks<CardUid> for Undeath {}

impl CardBehavior for Undeath {
    fn ported(&self) -> bool {
        false
    }
}
