// PORT-STATUS: done
//! `Invoke` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Invoke.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Invoke : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon),
//         EnergyHoverTip
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new SummonVar(2m),
//         new EnergyVar(2)
//     });
//     public Invoke()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, Necrobinder.GetSummonAnimIfApplicable(Owner.Character), Necrobinder.GetSummonDelayIfApplicable(Owner.Character));
//         await PowerCmd.Apply<SummonNextTurnPower>(choiceContext, Owner.Creature, DynamicVars.Summon.IntValue, Owner.Creature, this);
//         await PowerCmd.Apply<EnergyNextTurnPower>(choiceContext, Owner.Creature, DynamicVars.Energy.IntValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Summon.UpgradeValueBy(1m);
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Invoke;

impl Hooks<CardUid> for Invoke {}

impl CardBehavior for Invoke {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let summon = Dec::from_i32(cx.card(me).var_int(Var::Summon));
        PowerCmd::apply(cx, PowerId::SummonNextTurnPower, cx.owner_creature(me), summon, Some(cx.owner_creature(me)), Some(me))?;
        let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
        PowerCmd::apply(cx, PowerId::EnergyNextTurnPower, cx.owner_creature(me), energy, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
