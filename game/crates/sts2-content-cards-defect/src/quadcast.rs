// PORT-STATUS: done
//! `Quadcast` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Quadcast.cs`
//
// Other overrides: OrbEvokeType, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Quadcast : CardModel
// {
//     public override OrbEvokeType OrbEvokeType => OrbEvokeType.Front;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(4));
//     public Quadcast()
//         : base(1, CardType.Skill, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (Owner.PlayerCombatState.OrbQueue.Orbs.Count <= 0)
//         {
//             return;
//         }
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//         {
//             await OrbCmd.EvokeNext(choiceContext, Owner, i == DynamicVars.Repeat.IntValue - 1);
//             if (i != DynamicVars.Repeat.IntValue - 1)
//             {
//                 await Cmd.CustomScaledWait(0.15f, 0.25f);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Quadcast;

impl Hooks<CardUid> for Quadcast {}

impl CardBehavior for Quadcast {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        if cx.pc(cx.owner(me)).orbs.is_empty() {
            return Ok(());
        }
        let mut i = 0;
        while i < cx.card(me).var_int(Var::Repeat) {
            let dequeue = i == cx.card(me).var_int(Var::Repeat) - 1;
            OrbCmd::evoke_next(cx, cx.owner(me), dequeue)?;
            i += 1;
        }
        Ok(())
    }
}
