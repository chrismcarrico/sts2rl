// PORT-STATUS: done
//! `KnifeTrap` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/KnifeTrap.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class KnifeTrap : CardModel
// {
//     private const string _calculatedShivsKey = "CalculatedShivs";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>(IsUpgraded));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedShivs").WithMultiplier((CardModel card, Creature? _) => PileType.Exhaust.GetPile(card.Owner).Cards.Count((CardModel c) => c.Tags.Contains(CardTag.Shiv)))
//     });
//     public KnifeTrap()
//         : base(2, CardType.Skill, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         IEnumerable<CardModel> enumerable = PileType.Exhaust.GetPile(Owner).Cards.Where((CardModel c) => c.Tags.Contains(CardTag.Shiv)).ToList();
//         bool flag = true;
//         foreach (CardModel item in enumerable)
//         {
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(item, CardPreviewStyle.None);
//             }
//             await CardCmd.AutoPlay(choiceContext, item, cardPlay.Target, AutoPlayType.Default, skipXCapture: false, !flag);
//             flag = false;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct KnifeTrap;

impl Hooks<CardUid> for KnifeTrap {}

impl CardBehavior for KnifeTrap {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");

        let shivs: Vec<CardUid> = cx.pc(cx.owner(me)).exhaust.iter().copied().filter(|c| cx.card(*c).tags().contains(Tags::SHIV)).collect();
        for item in shivs {
            if cx.card(me).is_upgraded() {
                CardCmd::upgrade(cx.g, item);
            }
            // The last argument of the C# call (`skipCardPileVisuals`) is presentation.
            CardCmd::auto_play(cx, item, Some(target), AutoPlayType::Default, false)?;
        }
        Ok(())
    }

    /// Shivs in the exhaust pile (`CalculatedShivs`, shown on the card).
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        let n = g.pc(g.owner(_me)).exhaust.iter().filter(|c| g.card(**c).tags().contains(Tags::SHIV)).count();
        Dec::from_i32(n as i32)
    }

}
