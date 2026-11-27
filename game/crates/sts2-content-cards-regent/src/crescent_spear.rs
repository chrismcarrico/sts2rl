// PORT-STATUS: done
//! `CrescentSpear` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CrescentSpear.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CrescentSpear : CardModel
// {
//     public override int CanonicalStarCost => 1;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(8m),
//         new ExtraDamageVar(2m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => card.Owner.PlayerCombatState.AllCards.Count((CardModel c) => c.CanonicalStarCost >= 0 || c.HasStarCostX))
//     });
//     public CrescentSpear()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_starry_impact")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.ExtraDamage.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrescentSpear;

impl Hooks<CardUid> for CrescentSpear {}

impl CardBehavior for CrescentSpear {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack_calculated(me, Var::CalculatedDamage).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        // `PlayerCombatState.AllCards.Count(c => c.CanonicalStarCost >= 0 || c.HasStarCostX)`
        let c = g.combat();
        let n = ALL_PILES
            .iter()
            .flat_map(|p| c.pcs[g.owner(me).idx()].pile(*p).iter())
            .filter(|u| {
                let d = g.card(**u).def();
                d.star_cost >= 0 || d.star_x
            })
            .count();
        Dec::from_i32(n as i32)
    }
}
