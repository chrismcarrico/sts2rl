// PORT-STATUS: done
//! `ByrdonisEgg` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ByrdonisEgg.cs`
//
// Hooks overridden in C#: TryModifyRestSiteOptions
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ByrdonisEgg : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public ByrdonisEgg()
//         : base(-1, CardType.Quest, CardRarity.Quest, TargetType.None)
//     {
//     }
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         options.Add(new HatchRestSiteOption(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ByrdonisEgg;

hooks! { impl Hooks<CardUid> for ByrdonisEgg {
    fn try_modify_rest_site_options(&self, cx: &mut Cx, me: CardUid, player: PlayerId, options: &mut Vec<RestOption>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        options.push(RestOption::Hatch);
        *modified = true;
        Ok(())
    }
}}

impl CardBehavior for ByrdonisEgg {}
