// PORT-STATUS: done
//! `Armaments` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Armaments.cs`
//
// Other overrides: GainsBlock, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Armaments : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(5m, ValueProp.Move));
//     public Armaments()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         if (IsUpgraded)
//         {
//             foreach (CardModel item in PileType.Hand.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable))
//             {
//                 CardCmd.Upgrade(item);
//             }
//             return;
//         }
//         CardModel cardModel = await CardSelectCmd.FromHandForUpgrade(choiceContext, Owner, this);
//         if (cardModel != null)
//         {
//             CardCmd.Upgrade(cardModel);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Armaments;

impl Hooks<CardUid> for Armaments {}

impl CardBehavior for Armaments {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        if cx.card(me).is_upgraded() {
            let cards: Vec<CardUid> = cx.pc(cx.owner(me)).hand.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
            for c in cards {
                CardCmd::upgrade(cx.g, c);
            }
            return Ok(());
        }
        if let Some(c) = CardSelectCmd::from_hand_for_upgrade(cx, cx.owner(me), ModelRef::Card(me))? {
            CardCmd::upgrade(cx.g, c);
        }
        Ok(())
    }
}
