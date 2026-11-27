// PORT-STATUS: done
//! `Dualcast` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Dualcast.cs`
//
// Other overrides: OrbEvokeType, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Dualcast : CardModel
// {
//     public override OrbEvokeType OrbEvokeType => OrbEvokeType.Front;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Evoke));
//     public Dualcast()
//         : base(1, CardType.Skill, CardRarity.Basic, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (Owner.PlayerCombatState.OrbQueue.Orbs.Count > 0)
//         {
//             await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//             await OrbCmd.EvokeNext(choiceContext, Owner, dequeue: false);
//             await Cmd.CustomScaledWait(0.1f, 0.25f);
//             await OrbCmd.EvokeNext(choiceContext, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Dualcast;

impl Hooks<CardUid> for Dualcast {}

impl CardBehavior for Dualcast {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        if !cx.pc(cx.owner(_me)).orbs.is_empty() {
            OrbCmd::evoke_next(cx, cx.owner(_me), false)?;
            OrbCmd::evoke_next(cx, cx.owner(_me), true)?;
        }
        Ok(())
    }
}
