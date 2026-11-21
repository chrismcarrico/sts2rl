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

    /// `Owner.Creature` in single player.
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
    /// `CombatState.PlayerCreatures`
    pub fn player_creatures(&self) -> Vec<CreatureId> {
        vec![CreatureId::PLAYER]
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
    /// `Player.Osty`
    pub fn osty(&self) -> Option<CreatureId> {
        let c = self.combat.as_deref()?;
        c.pcs[0].pets.iter().copied().find(|&p| self.creature(p).monster_id() == Some(MonsterId::Osty))
    }
    pub fn is_osty_alive(&self) -> bool {
        self.osty().is_some_and(|o| self.is_alive(o))
    }
    pub fn is_osty_missing(&self) -> bool {
        !self.is_osty_alive()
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

    /// `Player.GetRelic<T>()`
    pub fn get_relic(&self, id: RelicId) -> Option<RelicRef> {
        self.players[0].relics.iter().find(|r| r.id == id).map(|r| r.uid)
    }
    #[inline]
    pub fn has_relic(&self, id: RelicId) -> bool {
        self.get_relic(id).is_some()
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
            Some(d) => self.creature(owner).is_player && self.combat().pcs[0].pets.contains(&d),
            None => false,
        }
    }

    /// `PlayerCombatState.AllCards` as a snapshot (hand, draw, discard, exhaust, play); empty outside combat.
    pub fn all_combat_cards(&self) -> Vec<CardUid> {
        let Some(cb) = self.combat.as_deref() else { return Vec::new() };
        ALL_PILES.iter().flat_map(|p| cb.pcs[0].pile(*p).iter().copied()).collect()
    }

    /// `creature.PetOwner?.Creature`: the player's creature for a pet, else `None`.
    pub fn pet_owner_creature(&self, creature: CreatureId) -> Option<CreatureId> {
        if self.creature(creature).is_pet {
            Some(self.player_creature())
        } else {
            None
        }
    }
}
