// PORT-STATUS: done
//! `Byrdpip` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Byrdpip.cs`
//
// Hooks overridden in C#: BeforeCombatStart
// Other overrides: AddsPet, Rarity, HasUponPickupEffect, SpawnsPets, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Byrdpip : RelicModel
// {
//     private string _skin = SkinOptions[0];
//     public override bool AddsPet => true;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool HasUponPickupEffect => true;
//     public override bool SpawnsPets => true;
//     public static string[] SkinOptions => new string[4] { "version1", "version2", "version3", "version4" };
//     [SavedProperty]
//     public string Skin
//     {
//         get
//         {
//             return _skin;
//         }
//         set
//         {
//             AssertMutable();
//             _skin = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<ByrdSwoop>();
//     public override async Task AfterObtained()
//     {
//         Skin = new Rng(Owner, Id).NextItem(SkinOptions);
//         List<CardModel> list = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c is ByrdonisEgg).ToList();
//         if (CombatManager.Instance.IsInProgress)
//         {
//             list.AddRange(Owner.PlayerCombatState.AllCards.Where((CardModel c) => c is ByrdonisEgg));
//         }
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformTo<ByrdSwoop>(item);
//         }
//         if (CombatManager.Instance.IsInProgress)
//         {
//             await SummonPet();
//         }
//     }
//     public override async Task BeforeCombatStart()
//     {
//         await SummonPet();
//     }
//     private async Task SummonPet()
//     {
//         await PlayerCmd.AddPet<MegaCrit.Sts2.Core.Models.Monsters.Byrdpip>(Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct Byrdpip;

// DROPPED: Skin: cosmetic, rolled from a fresh `new Rng(Owner, Id)` that nothing else shares.

/// `SummonPet()`
fn summon_pet(cx: &mut Cx, me: RelicRef) -> R {
    // MP: `PlayerCmd.AddPet<Byrdpip>(Owner)`
    OstyCmd::add_pet(cx, cx.owner(me), MonsterId::Byrdpip)?;
    Ok(())
}

hooks! { impl Hooks<RelicRef> for Byrdpip {
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        summon_pet(cx, _me)
    }
}}

impl RelicBehavior for Byrdpip {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `Owner.Deck` / `Owner.PlayerCombatState.AllCards`
        let owner = cx.owner(_me);
        let mut list: Vec<CardUid> = cx.player(owner).deck.iter().copied().filter(|c| cx.card(*c).id == CardId::ByrdonisEgg).collect();
        if hook::in_progress(cx.g) {
            for pile in ALL_PILES {
                list.extend(cx.combat().pcs[owner.idx()].pile(pile).iter().copied().filter(|c| cx.card(*c).id == CardId::ByrdonisEgg));
            }
        }
        for item in list {
            CardCmd::transform_to(cx, item, CardId::ByrdSwoop)?;
        }
        if hook::in_progress(cx.g) {
            summon_pet(cx, _me)?;
        }
        Ok(())
    }
}
