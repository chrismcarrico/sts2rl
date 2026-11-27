// PORT-STATUS: done
//! `DistinguishedCape` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DistinguishedCape.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DistinguishedCape : RelicModel
// {
//     public const int maxHpLoss = 9;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Apparition>();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new HpLossVar(9m),
//         new CardsVar(3)
//     });
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.LoseMaxHp(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.HpLoss.BaseValue, isFromCard: false);
//         List<CardPileAddResult> results = new List<CardPileAddResult>();
//         for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//         {
//             CardModel card = Owner.RunState.CreateCard<Apparition>(Owner);
//             List<CardPileAddResult> list = results;
//             list.Add(await CardPileCmd.Add(card, PileType.Deck));
//         }
//         CardCmd.PreviewCardPileAdd(results, 2f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DistinguishedCape;

impl Hooks<RelicRef> for DistinguishedCape {}

impl RelicBehavior for DistinguishedCape {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let hp_loss = cx.relic_var(RelicId::DistinguishedCape, Var::HpLoss);
        CreatureCmd::lose_max_hp(cx, cx.owner_creature(_me), hp_loss, false)?;
        for _ in 0..cx.relic_var(RelicId::DistinguishedCape, Var::Cards).trunc_i32() {
            let card = run::create_card(cx.g, cx.owner(_me), CardId::Apparition);
            CardPileCmd::add_to(cx, card, PileType::Deck)?;
        }
        Ok(())
    }
}
