// PORT-STATUS: done
//! `HelicalDart` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/HelicalDart.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class HelicalDart : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DexterityPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Shiv>().Concat(new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>()));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Card.Tags.Contains(CardTag.Shiv))
//         {
//             Flash();
//             await PowerCmd.Apply<HelicalDartPower>(choiceContext, Owner.Creature, DynamicVars.Dexterity.IntValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HelicalDart;

hooks! { impl Hooks<RelicRef> for HelicalDart {
    fn after_card_played(&self, cx: &mut Cx, _me: RelicRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner && cardPlay.Card.Tags.Contains(CardTag.Shiv)`
        if cx.card(play.card).owner == cx.owner(_me) && cx.card(play.card).tags().contains(Tags::SHIV) {
            let p = cx.owner_creature(_me);
            let amount = Dec::from_i32(cx.relic_var(RelicId::HelicalDart, Var::DexterityPower).trunc_i32());
            PowerCmd::apply(cx, PowerId::HelicalDartPower, p, amount, Some(p), None)?;
        }
        Ok(())
    }

}}

impl RelicBehavior for HelicalDart {}
