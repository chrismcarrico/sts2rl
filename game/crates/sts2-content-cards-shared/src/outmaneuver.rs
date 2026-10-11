// PORT-STATUS: done
//! `Outmaneuver` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Outmaneuver.cs`
//
// Other overrides: VisualCardPool, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Outmaneuver : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<SilentCardPool>();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     public Outmaneuver()
//         : base(1, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<EnergyNextTurnPower>(choiceContext, Owner.Creature, DynamicVars.Energy.IntValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Outmaneuver;

impl Hooks<CardUid> for Outmaneuver {}

impl CardBehavior for Outmaneuver {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = Dec::from_i32(cx.card(me).var_int(Var::Energy));
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::EnergyNextTurnPower, amount)?;
        Ok(())
    }
}
