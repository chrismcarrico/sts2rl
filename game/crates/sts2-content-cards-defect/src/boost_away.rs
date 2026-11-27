// PORT-STATUS: done
//! `BoostAway` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BoostAway.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BoostAway : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Dazed>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(6m, ValueProp.Move));
//     public BoostAway()
//         : base(0, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         CardModel card = CombatState.CreateCard<Dazed>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, Owner));
//         await Cmd.Wait(0.5f);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoostAway;

impl Hooks<CardUid> for BoostAway {}

impl CardBehavior for BoostAway {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        let card = combat::create_card(cx.g, cx.owner(me), CardId::Dazed);
        CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Discard, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
