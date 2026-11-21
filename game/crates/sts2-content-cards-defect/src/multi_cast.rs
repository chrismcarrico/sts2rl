// PORT-STATUS: done
//! `MultiCast` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MultiCast.cs`
//
// Other overrides: HasEnergyCostX, OrbEvokeType, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MultiCast : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     public override OrbEvokeType OrbEvokeType => OrbEvokeType.All;
//     public MultiCast()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         int evokeCount = ResolveEnergyXValue();
//         if (IsUpgraded)
//         {
//             evokeCount++;
//         }
//         for (int i = 0; i < evokeCount; i++)
//         {
//             await OrbCmd.EvokeNext(choiceContext, Owner, i == evokeCount - 1);
//             await Cmd.Wait(0.25f);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MultiCast;

impl Hooks<CardUid> for MultiCast {}

impl CardBehavior for MultiCast {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let mut evoke_count = card::resolve_energy_x_value(cx.g, me);
        if cx.card(me).is_upgraded() {
            evoke_count += 1;
        }
        for i in 0..evoke_count {
            OrbCmd::evoke_next(cx, cx.owner(me), i == evoke_count - 1)?;
        }
        Ok(())
    }
}
