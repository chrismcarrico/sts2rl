// PORT-STATUS: done
//! `HighFive` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HighFive.cs`
//
// Other overrides: ShouldGlowRedInternal, IsPlayable, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HighFive : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override bool IsPlayable => !Owner.IsOstyMissing;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new OstyDamageVar(11m, ValueProp.Move),
//         new PowerVar<VulnerablePower>(2m)
//     });
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public HighFive()
//         : base(2, CardType.Attack, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).TargetingAllOpponents(CombatState)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//             await PowerCmd.Apply<VulnerablePower>(choiceContext, CombatState.HittableEnemies, DynamicVars.Vulnerable.BaseValue, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(2m);
//         DynamicVars.Vulnerable.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HighFive;

impl Hooks<CardUid> for HighFive {}

impl CardBehavior for HighFive {
    fn is_playable(&self, g: &Game, _me: CardUid) -> bool {
        !g.is_osty_missing()
    }

    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        if !crate::helpers_necrobinder::osty_check_missing(cx.g) {
            let osty = cx.osty().expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting_all_opponents(cx.g).execute(cx)?;
            let enemies = cx.hittable_enemies();
            PowerCmd::apply_all(cx, PowerId::VulnerablePower, &enemies, cx.card(me).var(Var::VulnerablePower), Some(cx.player_creature()), Some(me))?;
        }
        Ok(())
    }
}
