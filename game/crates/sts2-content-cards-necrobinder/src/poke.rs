// PORT-STATUS: done
//! `Poke` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Poke.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Poke : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new OstyDamageVar(6m, ValueProp.Move));
//     public Poke()
//         : base(0, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithAttackerAnim("attack_poke", 0.3f)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Poke;

impl Hooks<CardUid> for Poke {}

impl CardBehavior for Poke {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if !crate::helpers_necrobinder::osty_check_missing(cx.g) {
            let osty = cx.osty().expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting(cx.g, target).execute(cx)?;
        }
        Ok(())
    }
}
