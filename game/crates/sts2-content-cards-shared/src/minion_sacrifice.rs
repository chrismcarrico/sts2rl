// PORT-STATUS: stub
//! `MinionSacrifice` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MinionSacrifice.cs`
//
// Other overrides: GainsBlock, CanonicalTags, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MinionSacrifice : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Minion };
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(8m, ValueProp.Move));
//     public MinionSacrifice()
//         : base(0, CardType.Skill, CardRarity.Token, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MinionSacrifice;

impl Hooks<CardUid> for MinionSacrifice {}

impl CardBehavior for MinionSacrifice {
    fn ported(&self) -> bool {
        false
    }
}
