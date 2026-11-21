// PORT-STATUS: done
//! `Darkness` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Darkness.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Darkness : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<DarkOrb>()
//     });
//     public Darkness()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await OrbCmd.Channel<DarkOrb>(choiceContext, Owner);
//         IEnumerable<OrbModel> enumerable = Owner.PlayerCombatState.OrbQueue.Orbs.Where((OrbModel orb) => orb is DarkOrb);
//         int triggerCount = ((!IsUpgraded) ? 1 : 2);
//         foreach (OrbModel darknessOrb in enumerable)
//         {
//             for (int i = 0; i < triggerCount; i++)
//             {
//                 await OrbCmd.Passive(choiceContext, darknessOrb, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Darkness;

impl Hooks<CardUid> for Darkness {}

impl CardBehavior for Darkness {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        OrbCmd::channel(cx, cx.owner(me), OrbId::DarkOrb)?;
        let trigger_count = if !cx.card(me).is_upgraded() { 1 } else { 2 };
        // LAZY: `Orbs.Where(orb => orb is DarkOrb)` is enumerated over the live queue while the passives run.
        let mut idx = 0;
        while idx < cx.pc(cx.owner(me)).orbs.len() {
            let (orb, id) = (cx.pc(cx.owner(me)).orbs[idx].uid, cx.pc(cx.owner(me)).orbs[idx].id);
            if id == OrbId::DarkOrb {
                for _ in 0..trigger_count {
                    OrbCmd::passive(cx, orb, None)?;
                }
            }
            idx += 1;
        }
        Ok(())
    }
}
