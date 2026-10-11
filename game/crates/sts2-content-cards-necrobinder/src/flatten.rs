// PORT-STATUS: stub
//! `Flatten` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Flatten.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterAttack
// Other overrides: ShouldGlowGoldInternal, ShouldGlowRedInternal, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Flatten : CardModel
// {
//     protected override bool ShouldGlowGoldInternal => HasOstyAttackedThisTurn;
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new OstyDamageVar(12m, ValueProp.Move));
//     private bool HasOstyAttackedThisTurn => CombatManager.Instance.History.Entries.OfType<CreatureAttackedEntry>().Any((CreatureAttackedEntry e) => e.Actor == Owner.Osty && e.HappenedThisTurn(CombatState));
//     public Flatten()
//         : base(2, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(4m);
//     }
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         if (!HasOstyAttackedThisTurn)
//         {
//             return Task.CompletedTask;
//         }
//         ReduceCost();
//         return Task.CompletedTask;
//     }
//     public override Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (command.Attacker == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (command.Attacker != Owner.Osty)
//         {
//             return Task.CompletedTask;
//         }
//         ReduceCost();
//         return Task.CompletedTask;
//     }
//     private void ReduceCost()
//     {
//         EnergyCost.SetThisTurn(0);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Flatten;

impl Hooks<CardUid> for Flatten {}

impl CardBehavior for Flatten {
    fn ported(&self) -> bool {
        false
    }
}
