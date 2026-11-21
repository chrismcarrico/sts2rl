// PORT-STATUS: done
//! `Thunderclap` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Thunderclap.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Thunderclap : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(4m, ValueProp.Move),
//         new PowerVar<VulnerablePower>(1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public Thunderclap()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, CombatState.HittableEnemies, DynamicVars.Vulnerable.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Thunderclap;

impl Hooks<CardUid> for Thunderclap {}

impl CardBehavior for Thunderclap {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        let targets = cx.hittable_enemies();
        PowerCmd::apply_all(cx, PowerId::VulnerablePower, &targets, cx.card(me).var(Var::VulnerablePower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
