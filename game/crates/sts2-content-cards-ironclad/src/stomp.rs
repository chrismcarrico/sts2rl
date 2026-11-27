// PORT-STATUS: done
//! `Stomp` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Stomp.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, BeforeCardPlayed
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Stomp : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(12m, ValueProp.Move));
//     public Stomp()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.AttackAnimDelay);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NSpikeSplashVfx.Create(hittableEnemy));
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithAttackerAnim(Ironclad.GetHeavyAnimIfApplicable(Owner.Character), Ironclad.GetHeavyAttackDelayIfApplicable(Owner.Character))
//             .WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         if (IsClone)
//         {
//             return Task.CompletedTask;
//         }
//         int amount = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.CardPlay.Card.Type == CardType.Attack && e.CardPlay.Card.Owner == Owner && e.HappenedThisTurn(CombatState));
//         ReduceCostBy(amount);
//         return Task.CompletedTask;
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         ReduceCostBy(1);
//         return Task.CompletedTask;
//     }
//     private void ReduceCostBy(int amount)
//     {
//         EnergyCost.AddThisTurn(-amount);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Stomp;

/// `ReduceCostBy(amount)`
fn reduce_cost_by(g: &mut Game, me: CardUid, amount: i32) {
    g.card_mut(me).cost.add_this_turn(-amount);
}

hooks! { impl Hooks<CardUid> for Stomp {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: CardUid, card: CardUid) -> R {
        if card != me {
            return Ok(());
        }
        if cx.card(me).is_clone() {
            return Ok(());
        }
        let g: &Game = cx.g;
        // MP: `e.CardPlay.Card.Owner == Owner`
        let owner = g.owner(me);
        let amount = g.card_plays_finished().filter(|(e, play)| g.card(play.card).ty() == CardType::Attack && g.card(play.card).owner == owner && e.happened_this_turn(g)).count() as i32;
        reduce_cost_by(cx.g, me, amount);
        Ok(())
    }

    fn before_card_played(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.card(me).owner {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Attack {
            return Ok(());
        }
        reduce_cost_by(cx.g, me, 1);
        Ok(())
    }
}}

impl CardBehavior for Stomp {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // `CombatState.HittableEnemies` is only read to spawn VFX.
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
}
