// PORT-STATUS: done
//! `HandTrick` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HandTrick.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HandTrick : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Sly));
//     public HandTrick()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         CardModel cardModel = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: (CardModel card) => card.Type == CardType.Skill && !card.IsSlyThisTurn, source: this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.ApplySingleTurnSly(cardModel);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HandTrick;

impl Hooks<CardUid> for HandTrick {}

impl CardBehavior for HandTrick {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;

        let filter = |g: &Game, c: CardUid| g.card(c).ty() == CardType::Skill && !card::is_sly_this_turn(g, c);
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), Some(&filter), ModelRef::Card(me))?;
        if let Some(&c) = sel.first() {
            CardCmd::apply_single_turn_sly(cx.g, c);
        }
        Ok(())
    }
}
