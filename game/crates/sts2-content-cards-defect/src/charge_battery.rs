// PORT-STATUS: done
//! `ChargeBattery` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ChargeBattery.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ChargeBattery : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(7m, ValueProp.Move),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public ChargeBattery()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<EnergyNextTurnPower>(choiceContext, Owner.Creature, DynamicVars.Energy.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChargeBattery;

impl Hooks<CardUid> for ChargeBattery {}

impl CardBehavior for ChargeBattery {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        CreatureCmd::gain_block_var(cx, owner, me, Var::Block, Some(play))?;
        PowerCmd::apply(cx, PowerId::EnergyNextTurnPower, owner, cx.card(me).var(Var::Energy), Some(owner), Some(me))?;
        Ok(())
    }
}
