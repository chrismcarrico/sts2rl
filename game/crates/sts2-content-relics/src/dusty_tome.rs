// PORT-STATUS: done
//! `DustyTome` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DustyTome.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DustyTome : RelicModel
// {
//     private const string _ancientCardKey = "AncientCard";
//     private ModelId? _ancientCard;
//     private IEnumerable<IHoverTip> _extraHoverTips = Array.Empty<IHoverTip>();
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     [SavedProperty]
//     public ModelId? AncientCard
//     {
//         get
//         {
//             return _ancientCard;
//         }
//         set
//         {
//             AssertMutable();
//             _ancientCard = value;
//             if (_ancientCard != null)
//             {
//                 CardModel cardModel = SaveUtil.CardOrDeprecated(_ancientCard);
//                 _extraHoverTips = cardModel.HoverTips.Concat(new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard(cardModel, upgrade: true)));
//                 ((StringVar)DynamicVars["AncientCard"]).StringValue = cardModel.Title;
//             }
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("AncientCard"));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => _extraHoverTips;
//     public void SetupForPlayer(Player player)
//     {
//         IEnumerable<CardModel> items = from c in player.Character.CardPool.GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint)
//             where c.Rarity == CardRarity.Ancient && !ArchaicTooth.TranscendenceCards.Contains(c)
//             select c;
//         AncientCard = player.PlayerRng.Rewards.NextItem(items).Id;
//     }
//     public override async Task AfterObtained()
//     {
//         CardModel card = Owner.RunState.CreateCard(ModelDb.GetById<CardModel>(AncientCard), Owner);
//         CardCmd.Upgrade(card);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 2f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::shared::relics::dusty_tome::{setup_for_player, ANCIENT_CARD};

pub struct DustyTome;

impl Hooks<RelicRef> for DustyTome {}

impl RelicBehavior for DustyTome {
    /// The `AncientCard` StringVar (the card's title), empty until `SetupForPlayer`.
    fn text_vars(&self, _g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        let card = inst.and_then(|r| match r.state[ANCIENT_CARD] {
            0 => None,
            v => CardId::ALL.get((v - 1) as usize).copied(),
        });
        vec![("AncientCard", card.map_or(sts2_core::view::TextVar::Empty, sts2_core::view::TextVar::Card))]
    }
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        // In C# the Darv event calls `SetupForPlayer` when it builds its options and offers the
        // configured instance (`EventOption::with_relic_state`, slot `ANCIENT_CARD` = card id + 1).
        // Obtained any other way the tome has not been set up, so it is set up here.
        if cx.relic(me).expect("relic").state[ANCIENT_CARD] == 0 {
            let id = setup_for_player(cx.g, cx.owner(me));
            cx.relic_mut(me).expect("relic").state[ANCIENT_CARD] = id as i32 + 1;
        }
        let id = CardId::ALL[(cx.relic(me).expect("relic").state[ANCIENT_CARD] - 1) as usize];
        let card = run::create_card(cx.g, cx.owner(me), id);
        CardCmd::upgrade(cx.g, card);
        CardPileCmd::add_to(cx, card, PileType::Deck)?;
        Ok(())
    }
}
