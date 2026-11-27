// PORT-STATUS: done
//! `TrueGrit` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TrueGrit.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TrueGrit : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public TrueGrit()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         if (IsUpgraded)
//         {
//             CardModel cardModel = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(CardSelectorPrefs.ExhaustSelectionPrompt, 1), context: choiceContext, player: Owner, filter: null, source: this)).FirstOrDefault();
//             if (cardModel != null)
//             {
//                 await CardCmd.Exhaust(choiceContext, cardModel);
//             }
//             return;
//         }
//         CardPile pile = PileType.Hand.GetPile(Owner);
//         CardModel cardModel2 = Owner.RunState.Rng.CombatCardSelection.NextItem(pile.Cards);
//         if (cardModel2 != null)
//         {
//             await CardCmd.Exhaust(choiceContext, cardModel2);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TrueGrit;

impl Hooks<CardUid> for TrueGrit {}

impl CardBehavior for TrueGrit {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        if cx.card(me).is_upgraded() {
            let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::exhaust(1), None, ModelRef::Card(me))?;
            if let Some(&c) = sel.first() {
                CardCmd::exhaust(cx, c, false)?;
            }
            return Ok(());
        }
        let hand = cx.pc(cx.owner(me)).hand.clone();
        if let Some(c) = cx.rng(Stream::CombatCardSelection).next_item(&hand) {
            CardCmd::exhaust(cx, c, false)?;
        }
        Ok(())
    }
}
