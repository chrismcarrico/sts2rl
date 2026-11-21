// PORT-STATUS: done
//! `Transfigure` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Transfigure.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Transfigure : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         EnergyHoverTip,
//         HoverTipFactory.Static(StaticHoverTip.ReplayStatic)
//     });
//     public Transfigure()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> cardToTransfigure = await CardSelectCmd.FromHand(choiceContext, Owner, new CardSelectorPrefs(SelectionScreenPrompt, 1), null, this);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (CardModel item in cardToTransfigure)
//         {
//             if (!item.EnergyCost.CostsX && item.EnergyCost.GetWithModifiers(CostModifiers.None) >= 0)
//             {
//                 item.EnergyCost.AddThisCombat(1);
//             }
//             item.BaseReplayCount++;
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Transfigure;

impl Hooks<CardUid> for Transfigure {}

impl CardBehavior for Transfigure {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let card_to_transfigure = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), None, ModelRef::Card(me))?;
        for item in card_to_transfigure {
            // `GetWithModifiers(CostModifiers.None)`
            if !cx.card(item).cost.costs_x && card::cost_with_modifiers(cx.g, item, false, false) >= 0 {
                cx.card_mut(item).cost.add_this_combat(1);
            }
            cx.card_mut(item).base_replay_count += 1;
        }
        Ok(())
    }
}
