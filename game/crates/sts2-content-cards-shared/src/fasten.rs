// PORT-STATUS: done
//! `Fasten` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Fasten.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Fasten : CardModel
// {
//     private const string _extraBlockKey = "ExtraBlock";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             CardModel cardModel = null;
//             if (IsMutable && Owner != null)
//             {
//                 cardModel = Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint).First((CardModel c) => c.Tags.Contains(CardTag.Defend));
//             }
//             if (cardModel == null)
//             {
//                 cardModel = ModelDb.Card<DefendIronclad>();
//             }
//             return new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//             {
//                 HoverTipFactory.Static(StaticHoverTip.Block),
//                 HoverTipFactory.FromCard(cardModel)
//             });
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("ExtraBlock", 4m));
//     public Fasten()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<FastenPower>(choiceContext, Owner.Creature, DynamicVars["ExtraBlock"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["ExtraBlock"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fasten;

impl Hooks<CardUid> for Fasten {}

impl CardBehavior for Fasten {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = cx.card(me).var(Var::ExtraBlock);
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::FastenPower, amount)?;
        Ok(())
    }
}
