// PORT-STATUS: done
//! `Volley` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Volley.cs`
//
// Other overrides: HasEnergyCostX, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Volley : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public Volley()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(ResolveEnergyXValue()).FromCard(this)
//             .TargetingRandomOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Volley;

impl Hooks<CardUid> for Volley {}

impl CardBehavior for Volley {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let hits = card::resolve_energy_x_value(cx.g, me);
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting_random_opponents(true).execute(cx)?;
        Ok(())
    }
}
