// PORT-STATUS: done
//! `PrimalForce` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PrimalForce.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PrimalForce : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<GiantRock>(IsUpgraded));
//     public PrimalForce()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         List<CardModel> list = PileType.Hand.GetPile(Owner).Cards.Where((CardModel c) => c != null && c.IsTransformable && c.Type == CardType.Attack).ToList();
//         foreach (CardModel item in list)
//         {
//             CardModel cardModel = CombatState.CreateCard<GiantRock>(Owner);
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//             await CardCmd.Transform(item, cardModel);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PrimalForce;

impl Hooks<CardUid> for PrimalForce {}

impl CardBehavior for PrimalForce {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let list: Vec<CardUid> = cx.pc(cx.owner(me)).hand.iter().copied().filter(|c| card::is_transformable(cx.g, *c) && cx.card(*c).ty() == CardType::Attack).collect();
        for item in list {
            let card_model = combat::create_card(cx.g, cx.owner(me), CardId::GiantRock);
            if cx.card(me).is_upgraded() {
                CardCmd::upgrade(cx.g, card_model);
            }
            CardCmd::transform(cx, item, card_model)?;
        }
        Ok(())
    }
}
