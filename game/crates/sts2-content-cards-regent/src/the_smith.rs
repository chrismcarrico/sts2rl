// PORT-STATUS: done
//! `TheSmith` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheSmith.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheSmith : CardModel
// {
//     public override int CanonicalStarCost => 4;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new ForgeVar(30));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public TheSmith()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Forge.UpgradeValueBy(10m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::forge_var;

pub struct TheSmith;

impl Hooks<CardUid> for TheSmith {}

impl CardBehavior for TheSmith {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        forge_var(cx, me)
    }
}
