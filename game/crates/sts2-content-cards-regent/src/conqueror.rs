// PORT-STATUS: stub
//! `Conqueror` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Conqueror.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Conqueror : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new ForgeVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public Conqueror()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//         await PowerCmd.Apply<ConquerorPower>(choiceContext, cardPlay.Target, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Forge.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Conqueror;

impl Hooks<CardUid> for Conqueror {}

impl CardBehavior for Conqueror {
    fn ported(&self) -> bool {
        false
    }
}
