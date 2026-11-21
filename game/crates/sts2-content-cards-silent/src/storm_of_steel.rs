// PORT-STATUS: done
//! `StormOfSteel` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/StormOfSteel.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class StormOfSteel : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>(IsUpgraded));
//     public StormOfSteel()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> enumerable = PileType.Hand.GetPile(Owner).Cards.ToList();
//         int handSize = enumerable.Count();
//         await CardCmd.Discard(choiceContext, enumerable);
//         await Cmd.CustomScaledWait(0f, 0.25f);
//         IEnumerable<CardModel> enumerable2 = await Shiv.CreateInHand(Owner, handSize, CombatState);
//         if (!IsUpgraded)
//         {
//             return;
//         }
//         foreach (CardModel item in enumerable2)
//         {
//             CardCmd.Upgrade(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StormOfSteel;

impl Hooks<CardUid> for StormOfSteel {}

impl CardBehavior for StormOfSteel {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let hand = cx.pc(cx.owner(me)).hand.clone();
        let hand_size = hand.len() as i32;
        CardCmd::discard_many(cx, &hand)?;
        let shivs = shared::shiv::create_in_hand(cx, cx.owner(me), hand_size)?;
        if !cx.card(me).is_upgraded() {
            return Ok(());
        }
        for item in shivs {
            CardCmd::upgrade(cx.g, item);
        }

        Ok(())
    }
}
