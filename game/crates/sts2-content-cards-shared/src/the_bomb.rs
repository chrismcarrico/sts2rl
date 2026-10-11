// PORT-STATUS: done
//! `TheBomb` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheBomb.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheBomb : CardModel
// {
//     private const string _turnsKey = "Turns";
//     private const string _bombDamageKey = "BombDamage";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Turns", 3m),
//         new DynamicVar("BombDamage", 40m)
//     });
//     public TheBomb()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         (await PowerCmd.Apply<TheBombPower>(choiceContext, Owner.Creature, DynamicVars["Turns"].BaseValue, Owner.Creature, this)).SetDamage(DynamicVars["BombDamage"].BaseValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["BombDamage"].UpgradeValueBy(10m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheBomb;

/// `TheBombPower.SetDamage(damage)`: the power keeps its `Damage` var as a delta over the
/// canonical 40 in `data[0]` (`the_bomb_power::DAMAGE_DELTA`).
const THE_BOMB_POWER_DAMAGE_DELTA: usize = 0;

impl Hooks<CardUid> for TheBomb {}

impl CardBehavior for TheBomb {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let (turns, bomb_damage) = (cx.card(me).var(Var::Turns), cx.card(me).var(Var::BombDamage));
        let power = crate::helpers_cards_shared::apply_self(cx, me, PowerId::TheBombPower, turns)?;
        // C# dereferences the result unconditionally; `None` only happens while the combat is ending.
        if let Some(p) = power {
            let delta = (bomb_damage - cx.power_var(PowerId::TheBombPower, Var::Damage)).trunc_i32();
            cx.power_mut(p).data[THE_BOMB_POWER_DAMAGE_DELTA] = delta;
        }
        Ok(())
    }
}
