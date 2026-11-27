// PORT-STATUS: done
//! `CosmicIndifference` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CosmicIndifference.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CosmicIndifference : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(6m, ValueProp.Move));
//     public CosmicIndifference()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         CardSelectorPrefs prefs = new CardSelectorPrefs(SelectionScreenPrompt, 1);
//         PileType.Discard.GetPile(Owner);
//         CardModel cardModel = (await CardSelectCmd.FromCombatPile(choiceContext, PileType.Discard.GetPile(Owner), Owner, prefs)).FirstOrDefault();
//         bool flag = cardModel != null;
//         bool flag2 = flag;
//         if (flag2)
//         {
//             bool flag3;
//             switch (cardModel.Pile?.Type)
//             {
//             case PileType.Draw:
//             case PileType.Discard:
//                 flag3 = true;
//                 break;
//             default:
//                 flag3 = false;
//                 break;
//             }
//             flag2 = flag3;
//         }
//         if (flag2)
//         {
//             await CardPileCmd.Add(cardModel, PileType.Draw, CardPilePosition.Top);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CosmicIndifference;

impl Hooks<CardUid> for CosmicIndifference {}

impl CardBehavior for CosmicIndifference {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        let sel = CardSelectCmd::from_combat_pile(cx, cx.owner(me), PileType::Discard, Prefs::source(1), None)?;
        if let Some(&card_model) = sel.first() {
            if matches!(cx.card(card_model).pile, PileType::Draw | PileType::Discard) {
                CardPileCmd::add(cx, card_model, PileType::Draw, CardPilePosition::Top, None)?;
            }
        }
        Ok(())
    }
}
