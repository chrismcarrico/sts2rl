// PORT-STATUS: done
//! `Charge` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Charge.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Charge : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<MinionDiveBomb>(IsUpgraded));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public Charge()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         List<CardModel> selection = (await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner), Owner, new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, DynamicVars.Cards.IntValue))).ToList();
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (CardModel item in selection)
//         {
//             CardPileAddResult? cardPileAddResult = await CardCmd.TransformTo<MinionDiveBomb>(item);
//             if (IsUpgraded && cardPileAddResult.HasValue)
//             {
//                 CardCmd.Upgrade(cardPileAddResult.Value.cardAdded);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Charge;

impl Hooks<CardUid> for Charge {}

impl CardBehavior for Charge {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let selection = CardSelectCmd::from_combat_pile(cx, cx.owner(me), PileType::Draw, Prefs::transform(cx.card(me).var_int(Var::Cards)), None)?;
        for item in selection {
            // `CardCmd.TransformTo<MinionDiveBomb>(item)`: `original.CardScope.CreateCard<T>` (a combat card here).
            let replacement = combat::create_card(cx.g, cx.owner(me), CardId::MinionDiveBomb);
            let card_pile_add_result = CardCmd::transform(cx, item, replacement)?;
            if cx.card(me).is_upgraded() {
                if let Some(r) = card_pile_add_result {
                    CardCmd::upgrade(cx.g, r.card);
                }
            }
        }
        Ok(())
    }
}
