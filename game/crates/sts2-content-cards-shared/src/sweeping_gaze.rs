// PORT-STATUS: done
//! `SweepingGaze` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SweepingGaze.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalTags, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public class SweepingGaze : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Ethereal,
//         CardKeyword.Exhaust
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new OstyDamageVar(10m, ValueProp.Move));
//     public SweepingGaze()
//         : base(0, CardType.Attack, CardRarity.Token, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).TargetingRandomOpponents(CombatState)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SweepingGaze;

impl Hooks<CardUid> for SweepingGaze {}

impl CardBehavior for SweepingGaze {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // `Osty.CheckMissingWithAnim(Owner)`
        if cx.is_osty_alive_of(cx.owner(me)) {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting_random_opponents(true).execute(cx)?;
        }
        Ok(())
    }
}
