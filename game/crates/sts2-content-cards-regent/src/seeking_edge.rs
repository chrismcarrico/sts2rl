// PORT-STATUS: stub
//! `SeekingEdge` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SeekingEdge.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SeekingEdge : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new ForgeVar(7));
//     public SeekingEdge()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SeekingEdgePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Forge.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SeekingEdge;

impl Hooks<CardUid> for SeekingEdge {}

impl CardBehavior for SeekingEdge {
    fn ported(&self) -> bool {
        false
    }
}
