// PORT-STATUS: done
//! `YummyCookie` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/YummyCookie.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, IconBaseName, AfterCloned, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class YummyCookie : RelicModel
// {
//     private static CharacterModel? _cachedRandomCharacter;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override string IconBaseName
//     {
//         get
//         {
//             CharacterModel characterModel;
//             if (IsCanonical || Owner == null)
//             {
//                 if (_cachedRandomCharacter == null)
//                 {
//                     _cachedRandomCharacter = Rng.Chaotic.NextItem(ModelDb.AllCharacters);
//                 }
//                 characterModel = _cachedRandomCharacter;
//             }
//             else
//             {
//                 characterModel = Owner.Character;
//             }
//             if (!(characterModel is Ironclad))
//             {
//                 if (!(characterModel is Silent))
//                 {
//                     if (!(characterModel is Regent))
//                     {
//                         if (!(characterModel is Necrobinder))
//                         {
//                             if (characterModel is Defect)
//                             {
//                                 return "yummy_cookie_defect";
//                             }
//                             return "yummy_cookie_ironclad";
//                         }
//                         return "yummy_cookie_necro";
//                     }
//                     return "yummy_cookie_regent";
//                 }
//                 return "yummy_cookie_silent";
//             }
//             return "yummy_cookie_ironclad";
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(4));
//     protected override void AfterCloned()
//     {
//         base.AfterCloned();
//         RelicIconChanged();
//     }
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

pub struct YummyCookie;

impl Hooks<RelicRef> for YummyCookie {}

impl RelicBehavior for YummyCookie {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::YummyCookie, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_upgrade(cx, cx.owner(_me), Prefs::upgrade(n))?;
        for item in list {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}
