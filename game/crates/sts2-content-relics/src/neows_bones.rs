// PORT-STATUS: blocked
//! `NeowsBones` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NeowsBones.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NeowsBones : RelicModel
// {
//     private const string _relicCountKey = "Relics";
//     private const string _cursesCountKey = "Curses";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Relics", 2m),
//         new DynamicVar("Curses", 1m)
//     });
//     private static IEnumerable<RelicModel> GetValidRelics(Player owner)
//     {
//         return (from o in ModelDb.Event<Neow>().AllPossibleOptions
//             where o.Relic != null && o.Relic.IsAllowedAtNeow(owner) && !(o.Relic is NeowsBones)
//             select o.Relic).OfType<RelicModel>();
//     }
//     public override async Task AfterObtained()
//     {
//         List<RelicModel> list = GetValidRelics(Owner).ToList();
//         Owner.PlayerRng.Rewards.Shuffle(list);
//         List<Reward> rewards = list.Take(DynamicVars["Relics"].IntValue).Select((Func<RelicModel, Reward>)((RelicModel r) => new RelicReward(r, Owner))).ToList();
//         await new RewardsSet(Owner).WithCustomRewards(rewards).WithSkippingDisallowed().Offer();
//         List<CardModel> availableCurses = (from c in ModelDb.CardPool<CurseCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.CanBeGeneratedByModifiers
//             orderby c.Id
//             select c).ToList();
//         List<CardPileAddResult> curseResults = new List<CardPileAddResult>();
//         for (int i = 0; i < DynamicVars["Curses"].IntValue; i++)
//         {
//             CardModel cardModel = Owner.RunState.Rng.Niche.NextItem(availableCurses);
//             availableCurses.Remove(cardModel);
//             CardModel card = Owner.RunState.CreateCard(cardModel, Owner);
//             curseResults.Add(await CardPileCmd.Add(card, PileType.Deck));
//         }
//         CardCmd.PreviewCardPileAdd(curseResults, 2f);
//         await Cmd.Wait(0.75f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_b::add_random_curses;

pub struct NeowsBones;

/// `ModelDb.Event<Neow>().AllPossibleOptions` (their relics, in order): `CurseOptions`, `PositiveOptions`,
/// then the LavaRock, NeowsTalisman, NutritiousOyster, Pomander, SmallCapsule and StoneHumidifier options.
const NEOW_ALL_POSSIBLE_OPTIONS: [RelicId; 28] = [
    RelicId::CursedPearl,
    RelicId::HeftyTablet,
    RelicId::LargeCapsule,
    RelicId::LeafyPoultice,
    RelicId::NeowsBones,
    RelicId::PrecariousShears,
    RelicId::SilkenTress,
    RelicId::SilverCrucible,
    RelicId::ArcaneScroll,
    RelicId::BoomingConch,
    RelicId::FishingRod,
    RelicId::GoldenPearl,
    RelicId::Kaleidoscope,
    RelicId::LeadPaperweight,
    RelicId::LostCoffer,
    RelicId::MassiveScroll,
    RelicId::NeowsTorment,
    RelicId::NewLeaf,
    RelicId::PhialHolster,
    RelicId::PreciseScissors,
    RelicId::ScrollBoxes,
    RelicId::WingedBoots,
    RelicId::LavaRock,
    RelicId::NeowsTalisman,
    RelicId::NutritiousOyster,
    RelicId::Pomander,
    RelicId::SmallCapsule,
    RelicId::StoneHumidifier,
];

/// `GetValidRelics(owner)`
fn get_valid_relics(g: &Game) -> Vec<RelicId> {
    NEOW_ALL_POSSIBLE_OPTIONS.iter().copied().filter(|r| relic_b(*r).is_allowed_at_neow(g) && *r != RelicId::NeowsBones).collect()
}

impl Hooks<RelicRef> for NeowsBones {}

impl RelicBehavior for NeowsBones {
    fn ported(&self) -> bool {
        false
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let mut list = get_valid_relics(cx.g);
        cx.player_rng(PStream::Rewards).shuffle(&mut list);
        let n = cx.relic_var(RelicId::NeowsBones, Var::Relics).trunc_i32().max(0) as usize;
        let rewards: Vec<Reward> = list.into_iter().take(n).map(Reward::relic).collect();
        // BLOCKED(core): rewards-skipping-disallowed. C#: `new RewardsSet(Owner).WithCustomRewards(rewards)
        // .WithSkippingDisallowed().Offer()`; `offer_custom` lets the player proceed without taking the relics.
        rewards::offer_custom(cx, rewards)?;
        let curses = cx.relic_var(RelicId::NeowsBones, Var::Curses).trunc_i32();
        add_random_curses(cx, curses)
    }
}
