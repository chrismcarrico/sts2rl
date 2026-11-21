// PORT-STATUS: done
//! `MakeItSo` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MakeItSo.cs`
//
// Hooks overridden in C#: AfterCardPlayedLate
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MakeItSo : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(6m, ValueProp.Move),
//         new CardsVar(3)
//     });
//     public MakeItSo()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_starry_impact")
//             .Execute(choiceContext);
//     }
//     public override async Task AfterCardPlayedLate(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Card.Type == CardType.Skill && Pile.Type != PileType.Hand)
//         {
//             int num = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Type == CardType.Skill && e.CardPlay.Card.Owner == Owner);
//             if (num % DynamicVars.Cards.IntValue == 0)
//             {
//                 await CardPileCmd.Add(this, PileType.Hand);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct MakeItSo;

hooks! { impl Hooks<CardUid> for MakeItSo {
    fn after_card_played_late(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner && ...`
        let owner = cx.owner(me);
        if cx.card(play.card).owner == owner && cx.card(play.card).ty() == CardType::Skill && cx.card(me).pile != PileType::Hand {
            // MP: `... && e.CardPlay.Card.Owner == Owner`
            let num = cx
                .card_plays_finished()
                .filter(|(e, p)| e.happened_this_turn(cx.g) && cx.card(p.card).ty() == CardType::Skill && cx.card(p.card).owner == owner)
                .count() as i32;
            if num % cx.card(me).var_int(Var::Cards) == 0 {
                CardPileCmd::add_to(cx, me, PileType::Hand)?;
            }
        }
        Ok(())
    }
}}

impl CardBehavior for MakeItSo {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        Ok(())
    }
}
