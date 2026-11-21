// PORT-STATUS: done
//! `MeteorShower` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MeteorShower.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MeteorShower : CardModel
// {
//     public override int CanonicalStarCost => 2;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DamageVar(14m, ValueProp.Move),
//         new PowerVar<VulnerablePower>(2m),
//         new PowerVar<WeakPower>(2m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<WeakPower>(),
//         HoverTipFactory.FromPower<VulnerablePower>()
//     });
//     public MeteorShower()
//         : base(0, CardType.Attack, CardRarity.Ancient, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<WeakPower>(choiceContext, CombatState.HittableEnemies, DynamicVars.Weak.BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, CombatState.HittableEnemies, DynamicVars.Vulnerable.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(7m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MeteorShower;

impl Hooks<CardUid> for MeteorShower {}

impl CardBehavior for MeteorShower {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        // `HittableEnemies` is evaluated afresh for each of the two applications.
        let enemies = cx.hittable_enemies();
        PowerCmd::apply_all(cx, PowerId::WeakPower, &enemies, cx.card(me).var(Var::WeakPower), Some(cx.owner_creature(me)), Some(me))?;
        let enemies = cx.hittable_enemies();
        PowerCmd::apply_all(cx, PowerId::VulnerablePower, &enemies, cx.card(me).var(Var::VulnerablePower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
