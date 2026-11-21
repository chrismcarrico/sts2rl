// PORT-STATUS: done
//! `Stoke` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Stoke.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Stoke : CardModel
// {
//     public Stoke()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         List<CardModel> list = PileType.Hand.GetPile(Owner).Cards.ToList();
//         int exhaustCount = list.Count;
//         foreach (CardModel item in list)
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//         List<CardModel> cards = CardFactory.GetForCombat(Owner, Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), exhaustCount, Owner.RunState.Rng.CombatCardGeneration).ToList();
//         if (IsUpgraded)
//         {
//             CardCmd.Upgrade(cards, CardPreviewStyle.None);
//         }
//         await CardPileCmd.AddGeneratedCardsToCombat(cards, PileType.Hand, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Stoke;

impl Hooks<CardUid> for Stoke {}

impl CardBehavior for Stoke {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let list = cx.pc(cx.owner(me)).hand.clone();
        let exhaust_count = list.len();
        for item in list {
            CardCmd::exhaust(cx, item, false)?;
        }
        let pool = CardFactory::character_cards(cx.g, cx.owner(me));
        let cards = CardFactory::get_for_combat(cx.g, cx.owner(me), &pool, exhaust_count, Stream::CombatCardGeneration);
        if cx.card(me).is_upgraded() {
            CardCmd::upgrade_many(cx.g, &cards);
        }
        CardPileCmd::add_generated_cards_to_combat(cx, &cards, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
