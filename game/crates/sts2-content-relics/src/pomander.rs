// PORT-STATUS: done
//! `Pomander` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Pomander.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Pomander : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override async Task AfterObtained()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForUpgrade(prefs: new CardSelectorPrefs(CardSelectorPrefs.UpgradeSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             CardCmd.Upgrade(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pomander;

impl Hooks<RelicRef> for Pomander {}

impl RelicBehavior for Pomander {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::Pomander, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_upgrade(cx, cx.owner(_me), Prefs::upgrade(n))?;
        for item in list {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}
