//! Read-only helpers over `Game` mirroring commonly used C# properties
//! (`Creature.IsHittable`, `GetPower<T>()`, `CombatState.GetOpponentsOf`, ...), plus
//! combat-history recording and queries.

use crate::dispatch;
use crate::dotnet::Dec;
use crate::gen::*;
use crate::state::*;
use crate::types::*;

impl Game {
    // ---- creatures

    /// `Creature.IsHittable`
    pub fn is_hittable(&self, c: CreatureId) -> bool {
        self.creature(c).is_alive() && dispatch::should_allow_hitting(self, c)
    }

    /// `Creature.CanReceivePowers`
    pub fn can_receive_powers(&self, c: CreatureId) -> bool {
        self.creature(c).in_combat && dispatch::should_allow_hitting(self, c)
    }

    #[inline]
    pub fn is_alive(&self, c: CreatureId) -> bool {
        self.creature(c).is_alive()
    }
    #[inline]
    pub fn is_dead(&self, c: CreatureId) -> bool {
        self.creature(c).is_dead()
    }

    /// The first player's creature. A placeholder from the single-player port: the multiplayer
    /// form is the owner of the model that runs (`owner_creature(me)`).
    #[deprecated(note = "MP: use owner_creature(me) / the relevant player's creature")]
    #[inline]
    pub fn player_creature(&self) -> CreatureId {
        CreatureId::PLAYER
    }

    /// `CombatState.GetCreaturesOnSide`
    pub fn creatures_on_side(&self, side: CombatSide) -> &[CreatureId] {
        let c = self.combat();
        if side == CombatSide::Enemy {
            &c.enemies
        } else {
            &c.allies
        }
    }
    /// `CombatState.GetOpponentsOf`
    pub fn opponents_of(&self, c: CreatureId) -> Vec<CreatureId> {
        self.creatures_on_side(self.creature(c).side.opposite()).to_vec()
    }
    /// `CombatState.GetTeammatesOf`
    pub fn teammates_of(&self, c: CreatureId) -> Vec<CreatureId> {
        self.creatures_on_side(self.creature(c).side).to_vec()
    }
    /// `CombatState.Enemies`
    pub fn enemies(&self) -> Vec<CreatureId> {
        self.combat().enemies.clone()
    }
    /// `CombatState.Creatures` (allies then enemies).
    pub fn all_creatures(&self) -> Vec<CreatureId> {
        let c = self.combat();
        c.allies.iter().chain(c.enemies.iter()).copied().collect()
    }
    /// `CombatState.HittableEnemies`
    pub fn hittable_enemies(&self) -> Vec<CreatureId> {
        self.combat().enemies.iter().copied().filter(|&e| self.is_hittable(e)).collect()
    }
    /// `CombatState.PlayerCreatures`: every player's creature, in slot order.
    pub fn player_creatures(&self) -> Vec<CreatureId> {
        self.player_ids().map(PlayerId::creature).collect()
    }
    /// `CombatState.ContainsCreature`
    pub fn contains_creature(&self, c: CreatureId) -> bool {
        let cb = self.combat();
        cb.allies.contains(&c) || cb.enemies.contains(&c)
    }
    pub fn monster(&self, c: CreatureId) -> &MonsterInst {
        self.creature(c).monster.as_ref().expect("creature is not a monster")
    }
    pub fn monster_mut(&mut self, c: CreatureId) -> &mut MonsterInst {
        self.creature_mut(c).monster.as_mut().expect("creature is not a monster")
    }
    /// The first player's Osty.
    #[deprecated(note = "MP: use osty_of(player)")]
    pub fn osty(&self) -> Option<CreatureId> {
        self.osty_of(PlayerId::P0)
    }
    #[deprecated(note = "MP: use is_osty_alive_of(player)")]
    pub fn is_osty_alive(&self) -> bool {
        self.is_osty_alive_of(PlayerId::P0)
    }
    #[deprecated(note = "MP: use !is_osty_alive_of(player)")]
    pub fn is_osty_missing(&self) -> bool {
        !self.is_osty_alive_of(PlayerId::P0)
    }
    /// `Player.IsOstyAlive`
    pub fn is_osty_alive_of(&self, p: PlayerId) -> bool {
        self.osty_of(p).is_some_and(|o| self.is_alive(o))
    }

    // ---- powers

    /// `Creature.Powers` as handles, in application order.
    pub fn powers_of(&self, c: CreatureId) -> impl Iterator<Item = PowerRef> + '_ {
        self.creature(c).powers.iter().map(move |&uid| PowerRef { owner: c, uid })
    }
    /// `Creature.GetPower<T>()`
    pub fn get_power(&self, c: CreatureId, id: PowerId) -> Option<PowerRef> {
        let combat = self.combat.as_deref()?;
        self.creature(c).powers.iter().copied().find(|u| combat.powers[u.idx()].id == id).map(|uid| PowerRef { owner: c, uid })
    }
    /// `Creature.GetPowerInstances<T>()`
    pub fn get_power_instances(&self, c: CreatureId, id: PowerId) -> Vec<PowerRef> {
        let Some(combat) = self.combat.as_deref() else { return Vec::new() };
        self.creature(c).powers.iter().copied().filter(|u| combat.powers[u.idx()].id == id).map(|uid| PowerRef { owner: c, uid }).collect()
    }
    #[inline]
    pub fn has_power(&self, c: CreatureId, id: PowerId) -> bool {
        self.get_power(c, id).is_some()
    }
    /// `Creature.GetPowerAmount<T>()`
    #[inline]
    pub fn power_amount(&self, c: CreatureId, id: PowerId) -> i32 {
        self.get_power(c, id).map_or(0, |p| self.power(p).amount)
    }
    /// A power's canonical dynamic var.
    pub fn power_var(&self, id: PowerId, key: Var) -> Dec {
        id.def().vars.iter().find(|v| v.key == key).unwrap_or_else(|| panic!("power {id:?} has no var {key:?}")).base
    }

    // ---- relics / potions

    /// The first player's `GetRelic<T>()`.
    #[deprecated(note = "MP: use get_relic_of(player, id)")]
    pub fn get_relic(&self, id: RelicId) -> Option<RelicRef> {
        self.get_relic_of(PlayerId::P0, id)
    }
    #[deprecated(note = "MP: use has_relic_of(player, id)")]
    #[inline]
    pub fn has_relic(&self, id: RelicId) -> bool {
        self.get_relic_of(PlayerId::P0, id).is_some()
    }
    /// `Player.GetRelic<T>()`
    pub fn get_relic_of(&self, p: PlayerId, id: RelicId) -> Option<RelicRef> {
        self.player(p).relics.iter().find(|r| r.id == id).map(|r| r.uid)
    }
    #[inline]
    pub fn has_relic_of(&self, p: PlayerId, id: RelicId) -> bool {
        self.get_relic_of(p, id).is_some()
    }
    pub fn relic_var(&self, id: RelicId, key: Var) -> Dec {
        id.def().vars.iter().find(|v| v.key == key).unwrap_or_else(|| panic!("relic {id:?} has no var {key:?}")).base
    }
    pub fn potion_var(&self, id: PotionId, key: Var) -> Dec {
        id.def().vars.iter().find(|v| v.key == key).unwrap_or_else(|| panic!("potion {id:?} has no var {key:?}")).base
    }

    // ---- combat history

    pub fn history_add(&mut self, actor: Option<CreatureId>, kind: HistoryKind) {
        let c = self.combat_mut();
        let (round, side, turn) = (c.round, c.side, c.turn_number);
        c.history.entries.push(HistoryEntry { kind, actor, round, side, turn });
    }
    #[inline]
    pub fn history(&self) -> &[HistoryEntry] {
        &self.combat().history.entries
    }
    /// `CombatManager.Instance.History.CardPlaysFinished`
    pub fn card_plays_finished(&self) -> impl Iterator<Item = (&HistoryEntry, &CardPlay)> + '_ {
        self.history().iter().filter_map(|e| match &e.kind {
            HistoryKind::CardPlayFinished { play, .. } => Some((e, play)),
            _ => None,
        })
    }
    /// `CombatManager.Instance.History.CardPlaysStarted`
    pub fn card_plays_started(&self) -> impl Iterator<Item = (&HistoryEntry, &CardPlay)> + '_ {
        self.history().iter().filter_map(|e| match &e.kind {
            HistoryKind::CardPlayStarted { play } => Some((e, play)),
            _ => None,
        })
    }
}

impl HistoryEntry {
    /// `HappenedThisTurn(combatState)`
    pub fn happened_this_turn(&self, g: &Game) -> bool {
        let Some(c) = g.combat.as_deref() else { return false };
        self.round == c.round && self.side == c.side && self.turn == c.turn_number
    }
    /// `HappenedLastPlayerTurn(player)`
    pub fn happened_last_player_turn(&self, g: &Game) -> bool {
        let Some(c) = g.combat.as_deref() else { return false };
        self.turn == c.turn_number - 1
    }
}

impl Game {
    /// `dealer == owner || owner.Pets.Contains(dealer)` (`Creature.Pets` is empty for a monster).
    pub fn is_owner_or_pet(&self, owner: CreatureId, dealer: Option<CreatureId>) -> bool {
        if dealer == Some(owner) {
            return true;
        }
        match dealer {
            Some(d) => self.creature(owner).player.is_some_and(|p| self.combat().pcs[p.idx()].pets.contains(&d)),
            None => false,
        }
    }

    /// The first player's `PlayerCombatState.AllCards`.
    #[deprecated(note = "MP: use combat_cards_of(player)")]
    pub fn all_combat_cards(&self) -> Vec<CardUid> {
        self.combat_cards_of(PlayerId::P0)
    }

    /// `creature.PetOwner?.Creature`: the owning player's creature for a pet, else `None`.
    pub fn pet_owner_creature(&self, creature: CreatureId) -> Option<CreatureId> {
        self.creature(creature).pet_owner.map(PlayerId::creature)
    }
}

// ------------------------------------------------------------------ players and ownership

/// A model handle whose owning player can be looked up (`AbstractModel.Owner`).
pub trait Owned: Copy {
    fn model_ref(self) -> ModelRef;
}
impl Owned for ModelRef {
    fn model_ref(self) -> ModelRef {
        self
    }
}
impl Owned for PowerRef {
    fn model_ref(self) -> ModelRef {
        ModelRef::Power(self)
    }
}
impl Owned for RelicRef {
    fn model_ref(self) -> ModelRef {
        ModelRef::Relic(self)
    }
}
impl Owned for PotionRef {
    fn model_ref(self) -> ModelRef {
        ModelRef::Potion(self)
    }
}
impl Owned for OrbRef {
    fn model_ref(self) -> ModelRef {
        ModelRef::Orb(self)
    }
}
impl Owned for CardUid {
    fn model_ref(self) -> ModelRef {
        ModelRef::Card(self)
    }
}

impl Game {
    #[inline]
    pub fn player(&self, p: PlayerId) -> &Player {
        &self.players[p.idx()]
    }
    #[inline]
    pub fn player_mut(&mut self, p: PlayerId) -> &mut Player {
        &mut self.players[p.idx()]
    }
    /// The player's `PlayerCombatState`.
    #[inline]
    pub fn pc(&self, p: PlayerId) -> &PlayerCombat {
        &self.combat().pcs[p.idx()]
    }
    #[inline]
    pub fn pc_mut(&mut self, p: PlayerId) -> &mut PlayerCombat {
        &mut self.combat_mut().pcs[p.idx()]
    }
    /// Every player, in slot order (`RunState.Players`).
    pub fn player_ids(&self) -> impl Iterator<Item = PlayerId> + use<> {
        (0..self.players.len() as u8).map(PlayerId)
    }
    #[inline]
    pub fn is_multiplayer(&self) -> bool {
        self.players.len() > 1
    }
    /// `Creature.Player`: the player this creature is.
    #[inline]
    pub fn player_of(&self, c: CreatureId) -> Option<PlayerId> {
        self.creature(c).player
    }
    /// The player a creature acts for: itself if it is a player, its owner if it is a pet
    /// (`Creature.Player ?? Creature.PetOwner`).
    #[inline]
    pub fn controller_of(&self, c: CreatureId) -> Option<PlayerId> {
        let cr = self.creature(c);
        cr.player.or(cr.pet_owner)
    }
    /// `AbstractModel.Owner` as a player: the holder of a relic, potion, orb or card, the player
    /// (or pet owner) a power sits on, the owner of a pet. `None` for monsters and their powers.
    pub fn owner_of(&self, m: impl Owned) -> Option<PlayerId> {
        match m.model_ref() {
            ModelRef::Power(p) => self.controller_of(p.owner),
            ModelRef::Monster(c) => self.creature(c).pet_owner,
            ModelRef::Relic(r) => self.relic_owner(r),
            ModelRef::Potion(p) => self.potion_owner(p),
            ModelRef::Orb(o) => self.orb_owner(o),
            ModelRef::Card(c) | ModelRef::Affliction(c) | ModelRef::Enchantment(c) => Some(self.card(c).owner),
        }
    }
    /// `AbstractModel.Owner` of a model that belongs to a player (panics for monsters and their powers).
    pub fn owner(&self, m: impl Owned) -> PlayerId {
        self.owner_of(m).expect("model without an owning player")
    }
    /// `Owner.Creature` of a model that belongs to a player.
    pub fn owner_creature(&self, m: impl Owned) -> CreatureId {
        self.owner_of(m).expect("model without an owning player").creature()
    }
    /// `Player.Osty`
    pub fn osty_of(&self, p: PlayerId) -> Option<CreatureId> {
        let c = self.combat.as_deref()?;
        c.pcs[p.idx()].pets.iter().copied().find(|&pet| self.creature(pet).monster_id() == Some(MonsterId::Osty))
    }
    /// `PlayerCombatState.AllCards` of player `p` (hand, draw, discard, exhaust, play); empty outside combat.
    pub fn combat_cards_of(&self, p: PlayerId) -> Vec<CardUid> {
        let Some(cb) = self.combat.as_deref() else { return Vec::new() };
        ALL_PILES.iter().flat_map(|pile| cb.pcs[p.idx()].pile(*pile).iter().copied()).collect()
    }
}
