// PORT-STATUS: done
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

/// `HasOstyAttackedThisTurn`
fn has_osty_attacked_this_turn(g: &Game) -> bool {
    let osty = g.osty();
    g.history().iter().any(|e| matches!(e.kind, HistoryKind::CreatureAttacked { .. }) && e.actor == osty && e.happened_this_turn(g))
}

/// `ReduceCost`
fn reduce_cost(g: &mut Game, me: CardUid) {
    g.card_mut(me).cost.set_this_turn(0, false);
}

hooks! { impl Hooks<CardUid> for Flatten {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: CardUid, card: CardUid) -> R {
        if card != me {
            return Ok(());
        }
        if !has_osty_attacked_this_turn(cx.g) {
            return Ok(());
        }
        reduce_cost(cx.g, me);
        Ok(())
    }

    fn after_attack(&self, cx: &mut Cx, me: CardUid, command: &mut DamageCmd::AttackCommand) -> R {
        if command.attacker.is_none() {
            return Ok(());
        }
        if command.attacker != cx.osty_of(cx.owner(me)) {
            return Ok(());
        }
        reduce_cost(cx.g, me);
        Ok(())
    }
}}

impl CardBehavior for Flatten {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if !cx.g.is_osty_missing() {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting(cx.g, target).execute(cx)?;
        }
        Ok(())
    }
}
