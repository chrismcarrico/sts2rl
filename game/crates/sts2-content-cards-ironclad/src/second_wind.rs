// PORT-STATUS: done
//! `SecondWind` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SecondWind.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SecondWind : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(5m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public SecondWind()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (CardModel item in GetCards().ToList())
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(2m);
//     }
//     private IEnumerable<CardModel> GetCards()
//     {
//         CardPile pile = PileType.Hand.GetPile(Owner);
//         return pile.Cards.Where((CardModel c) => c.Type != CardType.Attack);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SecondWind;

impl Hooks<CardUid> for SecondWind {}

impl CardBehavior for SecondWind {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // `GetCards().ToList()`
        let list: Vec<CardUid> = cx.pc(cx.owner(me)).hand.iter().copied().filter(|c| cx.card(*c).ty() != CardType::Attack).collect();
        for item in list {
            CardCmd::exhaust(cx, item, false)?;
            CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        }
        Ok(())
    }
}
