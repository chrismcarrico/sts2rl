// PORT-STATUS: done
//! `ManifestAuthority` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ManifestAuthority.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ManifestAuthority : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Move));
//     public ManifestAuthority()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         CardModel cardModel = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), 1, Owner.RunState.Rng.CombatCardGeneration).FirstOrDefault();
//         if (cardModel != null)
//         {
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct ManifestAuthority;

impl Hooks<CardUid> for ManifestAuthority {}

impl CardBehavior for ManifestAuthority {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        let card_model = CardFactory::get_distinct_for_combat(cx.g, cx.owner(me), &CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool), 1, Stream::CombatCardGeneration).first().copied();
        if let Some(card_model) = card_model {
            if cx.card(me).is_upgraded() {
                CardCmd::upgrade(cx.g, card_model);
            }
            CardPileCmd::add_generated_card_to_combat(cx, card_model, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
