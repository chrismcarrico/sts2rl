// PORT-STATUS: done
//! `BansheesCry` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BansheesCry.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterCardPlayed
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BansheesCry : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(33m, ValueProp.Move),
//         new EnergyVar(2)
//     });
//     public BansheesCry()
//         : base(9, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-2);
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
//         int num = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.WasEthereal && e.CardPlay.Card.Owner == Owner);
//         EnergyCost.AddThisCombat(-num * DynamicVars.Energy.IntValue);
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!cardPlay.Card.Keywords.Contains(CardKeyword.Ethereal))
//         {
//             return Task.CompletedTask;
//         }
//         EnergyCost.AddThisCombat(-DynamicVars.Energy.IntValue);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BansheesCry;

hooks! { impl Hooks<CardUid> for BansheesCry {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: CardUid, card: CardUid) -> R {
        if card != me {
            return Ok(());
        }
        if cx.card(me).is_clone() {
            return Ok(());
        }
        // MP: `e.WasEthereal && e.CardPlay.Card.Owner == Owner`
        let owner = cx.owner(me);
        let num = cx
            .card_plays_finished()
            .filter(|(e, play)| matches!(e.kind, HistoryKind::CardPlayFinished { was_ethereal: true, .. }) && cx.card(play.card).owner == owner)
            .count() as i32;
        let energy = cx.card(me).var_int(Var::Energy);
        cx.card_mut(me).cost.add_this_combat(-num * energy);
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        if !card::has_keyword(cx.g, play.card, Keywords::ETHEREAL) {
            return Ok(());
        }
        let energy = cx.card(me).var_int(Var::Energy);
        cx.card_mut(me).cost.add_this_combat(-energy);
        Ok(())
    }
}}

impl CardBehavior for BansheesCry {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
}
