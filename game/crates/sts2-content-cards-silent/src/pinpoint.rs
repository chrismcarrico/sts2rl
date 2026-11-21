// PORT-STATUS: done
//! `Pinpoint` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Pinpoint.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterCardPlayed
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Pinpoint : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(15m, ValueProp.Move));
//     public Pinpoint()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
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
//         int amount = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.CardPlay.Card.Type == CardType.Skill && e.CardPlay.Card.Owner == Owner && e.HappenedThisTurn(CombatState));
//         ReduceCostBy(amount);
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Skill)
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

/// `ReduceCostBy(amount)`
fn reduce_cost_by(g: &mut Game, me: CardUid, amount: i32) {
    g.card_mut(me).cost.add_this_turn(-amount);
}

pub struct Pinpoint;

hooks! { impl Hooks<CardUid> for Pinpoint {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: CardUid, card: CardUid) -> R {
        if card != me {
            return Ok(());
        }
        if cx.card(me).is_clone() {
            return Ok(());
        }
        // MP: `e.CardPlay.Card.Owner == Owner`
        let owner = cx.owner(me);
        let amount = cx.card_plays_finished().filter(|(e, p)| cx.card(p.card).ty() == CardType::Skill && cx.card(p.card).owner == owner && e.happened_this_turn(cx.g)).count() as i32;
        reduce_cost_by(cx.g, me, amount);
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.card(me).owner {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Skill {
            return Ok(());
        }
        reduce_cost_by(cx.g, me, 1);
        Ok(())
    }

}}

impl CardBehavior for Pinpoint {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
