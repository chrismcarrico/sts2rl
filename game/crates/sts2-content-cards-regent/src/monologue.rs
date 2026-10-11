// PORT-STATUS: done
//! `Monologue` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Monologue.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Monologue : CardModel
// {
//     private const string _powerKey = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public Monologue()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         MonologuePower monologuePower = await PowerCmd.Apply<MonologuePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//         if (monologuePower != null)
//         {
//             monologuePower.DynamicVars.Strength.BaseValue = DynamicVars["Power"].BaseValue;
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::apply_self;

/// `MonologuePower.DynamicVars.Strength` of an instance is kept as a delta over the canonical
/// value in `data[0]` of the power (see `monologue_power.rs`, `STRENGTH_DELTA`).
const MONOLOGUE_POWER_STRENGTH_DELTA: usize = 0;

pub struct Monologue;

impl Hooks<CardUid> for Monologue {}

impl CardBehavior for Monologue {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let monologue_power = apply_self(cx, me, PowerId::MonologuePower, Dec::ONE)?;
        if let Some(p) = monologue_power {
            // `monologuePower.DynamicVars.Strength.BaseValue = DynamicVars["Power"].BaseValue`
            let delta = (cx.card(me).var(Var::Power) - cx.power_var(PowerId::MonologuePower, Var::StrengthPower)).trunc_i32();
            cx.power_mut(p).data[MONOLOGUE_POWER_STRENGTH_DELTA] = delta;
        }
        Ok(())
    }
}
