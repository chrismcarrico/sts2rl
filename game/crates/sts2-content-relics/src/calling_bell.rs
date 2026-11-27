// PORT-STATUS: done
//! `CallingBell` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CallingBell.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CallingBell : RelicModel
// {
//     private const string _relicsKey = "Relics";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Relics", 3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<CurseOfTheBell>();
//     public override async Task AfterObtained()
//     {
//         await CardPileCmd.AddCurseToDeck<CurseOfTheBell>(Owner);
//         await Cmd.Wait(0.75f);
//         await RewardsCmd.OfferCustom(Owner, GenerateRewards());
//     }
//     private List<Reward> GenerateRewards()
//     {
//         int num2;
//         Span<Reward> span;
//         int num;
//         if (TestMode.IsOn)
//         {
//             num = 3;
//             List<Reward> list = new List<Reward>(num);
//             CollectionsMarshal.SetCount(list, num);
//             span = CollectionsMarshal.AsSpan(list);
//             num2 = 0;
//             span[num2] = new RelicReward(ModelDb.Relic<Anchor>().ToMutable(), Owner);
//             num2++;
//             span[num2] = new RelicReward(ModelDb.Relic<GremlinHorn>().ToMutable(), Owner);
//             num2++;
//             span[num2] = new RelicReward(ModelDb.Relic<MummifiedHand>().ToMutable(), Owner);
//             return list;
//         }
//         num2 = 3;
//         List<Reward> list2 = new List<Reward>(num2);
//         CollectionsMarshal.SetCount(list2, num2);
//         span = CollectionsMarshal.AsSpan(list2);
//         num = 0;
//         span[num] = new RelicReward(RelicRarity.Common, Owner);
//         num++;
//         span[num] = new RelicReward(RelicRarity.Uncommon, Owner);
//         num++;
//         span[num] = new RelicReward(RelicRarity.Rare, Owner);
//         return list2;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CallingBell;

impl Hooks<RelicRef> for CallingBell {}

impl RelicBehavior for CallingBell {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        CardPileCmd::add_curse_to_deck(cx, cx.owner(_me), CardId::CurseOfTheBell)?;
        // GenerateRewards(), TestMode.IsOff branch.
        let list = vec![Reward::relic_of_rarity(RelicRarity::Common), Reward::relic_of_rarity(RelicRarity::Uncommon), Reward::relic_of_rarity(RelicRarity::Rare)];
        rewards::offer_custom(cx, cx.owner(_me), list)
    }
}
