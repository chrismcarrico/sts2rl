// PORT-STATUS: done
//! `PrecariousShears` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PrecariousShears.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PrecariousShears : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new DamageVar(16m, ValueProp.Unpowered)
//     });
//     public override async Task AfterObtained()
//     {
//         foreach (CardModel item in await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner))
//         {
//             await CardPileCmd.RemoveFromDeck(item);
//         }
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Damage, null, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_b::var_props;

pub struct PrecariousShears;

impl Hooks<RelicRef> for PrecariousShears {}

impl RelicBehavior for PrecariousShears {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::PrecariousShears, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_removal(cx, cx.owner(_me), Prefs::remove(n), None)?;
        for item in list {
            CardPileCmd::remove_from_deck(cx, &[item])?;
        }
        let amount = cx.relic_var(RelicId::PrecariousShears, Var::Damage);
        CreatureCmd::damage_one(cx, cx.owner_creature(_me), amount, var_props(RelicId::PrecariousShears, Var::Damage), None, None)?;
        Ok(())
    }
}
