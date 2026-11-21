// PORT-STATUS: done
//! `Metamorphosis` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Metamorphosis.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Metamorphosis : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public Metamorphosis()
//         : base(2, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> forCombat = CardFactory.GetForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Attack
//             select c, DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration);
//         foreach (CardModel item in forCombat)
//         {
//             item.SetToFreeThisCombat();
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Draw, Owner, CardPilePosition.Random));
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Metamorphosis;

impl Hooks<CardUid> for Metamorphosis {}

impl CardBehavior for Metamorphosis {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(me)).into_iter().filter(|c| c.def().ty == CardType::Attack).collect();
        let count = cx.card(me).var_int(Var::Cards).max(0) as usize;
        let for_combat = CardFactory::get_for_combat(cx.g, cx.owner(me), &pool, count, Stream::CombatCardGeneration);
        for item in for_combat {
            cx.card_mut(item).set_to_free_this_combat();
            CardPileCmd::add_generated_card_to_combat(cx, item, PileType::Draw, true, CardPilePosition::Random)?;
        }
        Ok(())
    }
}
