// PORT-STATUS: done
//! `FightThrough` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FightThrough.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FightThrough : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Wound>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(13m, ValueProp.Move));
//     public FightThrough()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         for (int i = 0; i < 2; i++)
//         {
//             CardModel card = CombatState.CreateCard<Wound>(Owner);
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, Owner));
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FightThrough;

impl Hooks<CardUid> for FightThrough {}

impl CardBehavior for FightThrough {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        for _ in 0..2 {
            let card = combat::create_card(cx.g, cx.owner(me), CardId::Wound);
            CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Discard, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
