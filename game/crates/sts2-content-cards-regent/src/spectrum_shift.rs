// PORT-STATUS: done
//! `SpectrumShift` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SpectrumShift.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SpectrumShift : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public SpectrumShift()
//         : base(2, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SpectrumShiftPower>(choiceContext, Owner.Creature, DynamicVars.Cards.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::apply_self;

pub struct SpectrumShift;

impl Hooks<CardUid> for SpectrumShift {}

impl CardBehavior for SpectrumShift {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::SpectrumShiftPower, cx.card(me).var(Var::Cards))?;
        Ok(())
    }
}
