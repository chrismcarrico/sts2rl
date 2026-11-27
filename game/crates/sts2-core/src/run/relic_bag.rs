//! Port of `RelicGrabBag` and `RelicFactory`.

use crate::dotnet::Rng;
use crate::gen::*;
use crate::registry::relic_b;
use crate::state::*;
use crate::types::*;

use super::types::*;

const BAG_RARITIES: [RelicRarity; 4] = [RelicRarity::Common, RelicRarity::Uncommon, RelicRarity::Rare, RelicRarity::Shop];

/// `RelicPoolModel.GetUnlockedRelics` with everything unlocked.
pub fn unlocked_relics(pool: RelicPoolId) -> Vec<RelicId> {
    relic_pools_members(pool).to_vec()
}

impl RelicGrabBag {
    pub fn is_populated(&self) -> bool {
        !self.deques.is_empty()
    }

    fn deque_mut(&mut self, rarity: RelicRarity) -> &mut Vec<RelicId> {
        if let Some(i) = self.deques.iter().position(|(r, _)| *r == rarity) {
            return &mut self.deques[i].1;
        }
        self.deques.push((rarity, Vec::new()));
        &mut self.deques.last_mut().expect("just pushed").1
    }

    fn fill(&mut self, relics: Vec<RelicId>, rng: &mut Rng) {
        assert!(!self.is_populated(), "Grab bag was already populated.");
        for &r in &relics {
            self.deque_mut(r.def().rarity).push(r);
        }
        self.original = relics;
        for (_, d) in self.deques.iter_mut() {
            rng.shuffle(d);
        }
    }

    /// `Populate(Player player, Rng rng)`: shared + character pool, bag rarities only.
    pub fn populate_for_player(&mut self, character: CharacterId, rng: &mut Rng) {
        let mut list = unlocked_relics(RelicPoolId::SharedRelicPool);
        if let Some(p) = character.def().relic_pool {
            list.extend(unlocked_relics(p));
        }
        list.retain(|r| BAG_RARITIES.contains(&r.def().rarity));
        self.fill(list, rng);
    }

    /// `Populate(IEnumerable<RelicModel> relics, Rng rng)`
    pub fn populate(&mut self, relics: Vec<RelicId>, rng: &mut Rng) {
        self.fill(relics, rng);
    }

    /// `Remove(relic)`
    pub fn remove(&mut self, relic: RelicId) {
        for (_, d) in self.deques.iter_mut() {
            d.retain(|r| *r != relic);
        }
    }

    pub fn contains(&self, relic: RelicId) -> bool {
        self.deques.iter().any(|(_, d)| d.contains(&relic))
    }

    fn deque(&self, rarity: RelicRarity) -> Vec<RelicId> {
        self.deques.iter().find(|(r, _)| *r == rarity).map(|(_, d)| d.clone()).unwrap_or_default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bag {
    /// That player's `Player.RelicGrabBag`.
    Player(PlayerId),
    Shared,
}

fn bag(g: &Game, which: Bag) -> &RelicGrabBag {
    match which {
        Bag::Player(p) => &g.player(p).relic_bag,
        Bag::Shared => &g.run().shared_bag,
    }
}
fn bag_mut(g: &mut Game, which: Bag) -> &mut RelicGrabBag {
    match which {
        Bag::Player(p) => &mut g.player_mut(p).relic_bag,
        Bag::Shared => &mut g.run_mut().shared_bag,
    }
}

/// `RemoveDisallowedRelicsFromDeques(runState)`
fn remove_disallowed(g: &mut Game, which: Bag) {
    let all: Vec<RelicId> = bag(g, which).deques.iter().flat_map(|(_, d)| d.iter().copied()).collect();
    let disallowed: Vec<RelicId> = all.into_iter().filter(|r| !relic_b(*r).is_allowed(g)).collect();
    if !disallowed.is_empty() {
        for (_, d) in bag_mut(g, which).deques.iter_mut() {
            d.retain(|r| !disallowed.contains(r));
        }
    }
}

/// `GetAvailableDeque(rarity, runState, filter)`: the rarity whose deque should be used.
fn available_rarity(g: &mut Game, which: Bag, rarity: RelicRarity, filter: &dyn Fn(&Game, RelicId) -> bool) -> Option<RelicRarity> {
    remove_disallowed(g, which);
    let mut rarity = rarity;
    // `list = GetDeque(rarity)`: a rarity without a dictionary entry yields a detached empty list.
    let mut detached = !bag(g, which).deques.iter().any(|(r, _)| *r == rarity);
    if bag(g, which).deque(rarity).is_empty() && bag(g, which).refresh_allowed {
        // RefreshRarity (creates the entry only when an original relic has this rarity)
        let original: Vec<RelicId> = bag(g, which).original.iter().copied().filter(|r| r.def().rarity == rarity).collect();
        if !original.is_empty() {
            bag_mut(g, which).deque_mut(rarity).extend(original);
        }
        remove_disallowed(g, which);
    }
    loop {
        // After a refresh `list` still is the detached list, never the new dictionary entry:
        // the refreshed relics are not seen by this pull, which moves on to the next rarity.
        if !detached {
            let d = bag(g, which).deque(rarity);
            if d.iter().any(|r| filter(g, *r)) {
                return Some(rarity);
            }
        }
        detached = false;
        rarity = match rarity {
            RelicRarity::Shop => RelicRarity::Common,
            RelicRarity::Common => RelicRarity::Uncommon,
            RelicRarity::Uncommon => RelicRarity::Rare,
            _ => return None,
        };
    }
}

/// `RelicGrabBag.PullFromFront(rarity, filter, runState)`
pub fn pull_from_front(g: &mut Game, which: Bag, rarity: RelicRarity, filter: &dyn Fn(&Game, RelicId) -> bool) -> Option<RelicId> {
    let r = available_rarity(g, which, rarity, filter)?;
    let d = bag(g, which).deque(r);
    let i = d.iter().position(|x| filter(g, *x))?;
    Some(bag_mut(g, which).deque_mut(r).remove(i))
}

/// `RelicGrabBag.PullFromBack(rarity, filter, runState)`
pub fn pull_from_back(g: &mut Game, which: Bag, rarity: RelicRarity, filter: &dyn Fn(&Game, RelicId) -> bool) -> Option<RelicId> {
    let r = available_rarity(g, which, rarity, filter)?;
    let d = bag(g, which).deque(r);
    let i = d.iter().rposition(|x| filter(g, *x))?;
    Some(bag_mut(g, which).deque_mut(r).remove(i))
}

/// `RelicFactory.RollRarity(rng)`
pub fn roll_relic_rarity(rng: &mut Rng) -> RelicRarity {
    let num = rng.next_float(1.0);
    if num < 0.5 {
        RelicRarity::Common
    } else if num < 0.83 {
        RelicRarity::Uncommon
    } else {
        RelicRarity::Rare
    }
}

/// `RelicFactory.RollRarity(player)`
pub fn roll_relic_rarity_for_player(g: &mut Game, p: PlayerId) -> RelicRarity {
    roll_relic_rarity(g.player_rng(p, PStream::Rewards))
}

fn any(_: &Game, _: RelicId) -> bool {
    true
}

/// `RelicFactory.PullNextRelicFromFront(player, rarity, filter)`
pub fn pull_next_relic_from_front_filtered(g: &mut Game, p: PlayerId, rarity: RelicRarity, filter: &dyn Fn(&Game, RelicId) -> bool) -> RelicId {
    let relic = pull_from_front(g, Bag::Player(p), rarity, filter).unwrap_or(RelicId::Circlet);
    g.run_mut().shared_bag.remove(relic);
    relic
}

/// `RelicFactory.PullNextRelicFromFront(player, rarity)`
pub fn pull_next_relic_from_front_rarity(g: &mut Game, p: PlayerId, rarity: RelicRarity) -> RelicId {
    pull_next_relic_from_front_filtered(g, p, rarity, &any)
}

/// `RelicFactory.PullNextRelicFromFront(player)`
pub fn pull_next_relic_from_front(g: &mut Game, p: PlayerId) -> RelicId {
    let rarity = roll_relic_rarity_for_player(g, p);
    pull_next_relic_from_front_rarity(g, p, rarity)
}

/// `RelicFactory.PullNextRelicFromBack(player, rarity, filter)`
pub fn pull_next_relic_from_back(g: &mut Game, p: PlayerId, rarity: RelicRarity, filter: &dyn Fn(&Game, RelicId) -> bool) -> RelicId {
    let relic = pull_from_back(g, Bag::Player(p), rarity, filter).unwrap_or(RelicId::Circlet);
    g.run_mut().shared_bag.remove(relic);
    relic
}

/// `PotionFactory.GetPotionOptions(player, blacklist)`
pub fn potion_options(g: &Game, p: PlayerId, blacklist: &[PotionId]) -> Vec<PotionId> {
    let mut out: Vec<PotionId> = Vec::new();
    if let Some(p) = g.player(p).character.def().potion_pool {
        out.extend(potion_pools_members(p));
    }
    out.extend(potion_pools_members(PotionPoolId::SharedPotionPool));
    out.retain(|p| !blacklist.contains(p));
    out
}

/// `PotionFactory.CreateRandomPotion(options, count, rng)`
pub fn create_random_potions(options: Vec<PotionId>, count: usize, rng: &mut Rng) -> Vec<Option<PotionId>> {
    let mut list = options;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let num = rng.next_float(1.0);
        let rarity = if num <= 0.1 {
            PotionRarity::Rare
        } else if !(num <= 0.35) {
            PotionRarity::Common
        } else {
            PotionRarity::Uncommon
        };
        let candidates: Vec<PotionId> = list.iter().copied().filter(|p| p.def().rarity == rarity).collect();
        let item = rng.next_item(&candidates);
        if let Some(p) = item {
            if let Some(i) = list.iter().position(|x| *x == p) {
                list.remove(i);
            }
        }
        out.push(item);
    }
    out
}

/// `PotionFactory.CreateRandomPotionOutOfCombat(player, rng, blacklist)`
pub fn create_random_potion_out_of_combat(g: &Game, p: PlayerId, rng: &mut Rng, blacklist: &[PotionId]) -> Option<PotionId> {
    create_random_potions(potion_options(g, p, blacklist), 1, rng).into_iter().next().flatten()
}

/// `PotionFactory.CreateRandomPotionInCombat(player, rng, blacklist)`
pub fn create_random_potion_in_combat(g: &Game, p: PlayerId, rng: &mut Rng, blacklist: &[PotionId]) -> Option<PotionId> {
    let options: Vec<PotionId> = potion_options(g, p, blacklist).into_iter().filter(|p| p.def().gen_in_combat).collect();
    create_random_potions(options, 1, rng).into_iter().next().flatten()
}

/// `player.RelicGrabBag.HasAvailableRelics(runState)`: whether any rarity can still be pulled.
///
/// The C# also drops disallowed relics from the deques (and refreshes an empty rarity when the
/// bag allows it) as a side effect; every pull does the same first, so this read-only form is
/// observably identical. The multiplayer fallback deque is always empty in single player.
pub fn has_available_relics(g: &Game, p: PlayerId) -> bool {
    let bag = &g.player(p).relic_bag;
    let allowed = |r: RelicId| relic_b(r).is_allowed(g);
    let deque_has_any = |rarity: RelicRarity| bag.deques.iter().any(|(r, d)| *r == rarity && d.iter().any(|x| allowed(*x)));
    // `_rarities`
    for start in [RelicRarity::Common, RelicRarity::Uncommon, RelicRarity::Rare, RelicRarity::Shop] {
        // GetAvailableDeque(rarity, runState, _ => true)
        if !deque_has_any(start) && bag.refresh_allowed {
            // RefreshRarity only refills a deque that is empty once disallowed relics are removed.
            let empty = !bag.deques.iter().any(|(r, d)| *r == start && d.iter().any(|x| allowed(*x)));
            if empty && bag.original.iter().any(|x| x.def().rarity == start && allowed(*x)) {
                return true;
            }
        }
        let mut rarity = start;
        loop {
            if deque_has_any(rarity) {
                return true;
            }
            rarity = match rarity {
                RelicRarity::Shop => RelicRarity::Common,
                RelicRarity::Common => RelicRarity::Uncommon,
                RelicRarity::Uncommon => RelicRarity::Rare,
                _ => break,
            };
        }
    }
    false
}
