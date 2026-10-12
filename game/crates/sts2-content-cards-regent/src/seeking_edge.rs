// PORT-STATUS: done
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

use crate::helpers_regent::forge_var;
use sts2_core::cmd::power::apply_self;

pub struct SeekingEdge;

impl Hooks<CardUid> for SeekingEdge {}

impl CardBehavior for SeekingEdge {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::SeekingEdgePower, Dec::ONE)?;
        forge_var(cx, me)
    }
}
