// PORT-STATUS: done
//! `HeavenlyDrill` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HeavenlyDrill.cs`
//
// Other overrides: HasEnergyCostX, ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HeavenlyDrill : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     protected override bool ShouldGlowGoldInternal => Owner.PlayerCombatState.Energy >= DynamicVars.Energy.IntValue;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(8m, ValueProp.Move),
//         new EnergyVar(4)
//     });
//     public HeavenlyDrill()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         int num = ResolveEnergyXValue();
//         if (num >= DynamicVars.Energy.IntValue)
//         {
//             num *= 2;
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(num).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_giant_horizontal_slash", null, "slash_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HeavenlyDrill;

impl Hooks<CardUid> for HeavenlyDrill {}

impl CardBehavior for HeavenlyDrill {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let mut num = card::resolve_energy_x_value(cx.g, me);
        if num >= cx.card(me).var_int(Var::Energy) {
            num *= 2;
        }
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(num).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
