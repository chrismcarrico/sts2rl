//! Port of `DamageCmd.Attack(...)` / `AttackCommand` (the attack builder).

use crate::cmd::creature;
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::state::*;
use crate::types::*;
use crate::vars;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SourceType {
    None,
    Card,
    Monster,
}

#[derive(Clone, Debug)]
pub struct AttackCommand {
    damage_per_hit: Dec,
    /// `CalculatedDamageVar` of a card: re-evaluated per hit against the hit's single target.
    calculated: Option<(CardUid, Var)>,
    hit_count: i32,
    source: SourceType,
    single_target: Option<CreatureId>,
    multi_targeted: bool,
    allow_duplicates: bool,
    /// Set by `FromCard`: `attacker` is a stand-in for the card owner's creature until `Execute`
    /// resolves it (the builder has no access to the game).
    attacker_is_card_owner: bool,
    pub attacker: Option<CreatureId>,
    /// `ModelSource`
    pub model_source: Option<ModelRef>,
    pub target_side: CombatSide,
    pub damage_props: ValueProp,
    pub is_randomly_targeted: bool,
    /// One list of results per hit.
    pub results: Vec<Vec<DamageResult>>,
    /// Identity of this `AttackCommand` object within the combat (C# listeners keep the reference
    /// from `BeforeAttack` and compare it in `AfterAttack`): assigned, starting at 1, just before
    /// `Hook.BeforeAttack`; 0 for a command no listener has seen.
    serial: u32,
}

/// `DamageCmd.Attack(decimal damagePerHit)`
pub fn attack(damage_per_hit: Dec) -> AttackCommand {
    AttackCommand {
        damage_per_hit,
        calculated: None,
        hit_count: 1,
        source: SourceType::None,
        single_target: None,
        multi_targeted: false,
        allow_duplicates: true,
        attacker_is_card_owner: false,
        attacker: None,
        model_source: None,
        target_side: CombatSide::None,
        damage_props: ValueProp::MOVE,
        is_randomly_targeted: false,
        results: Vec::new(),
        serial: 0,
    }
}

/// `DamageCmd.Attack(CalculatedDamageVar)`: `key` is normally `Var::CalculatedDamage`.
pub fn attack_calculated(card: CardUid, key: Var) -> AttackCommand {
    let mut a = attack(Dec::from_i32(-1));
    a.calculated = Some((card, key));
    a
}

/// `AttackCommand.CreateContextAsync(combatState, choiceContext, cardSource)` (`AttackContext.CreateAsync`):
/// an attack made of separate `CreatureCmd.Damage` calls. `new AttackCommand(0m).FromCard(card)
/// .TargetingAllOpponents(combatState)` followed by `Hook.BeforeAttack`. Report each damage call
/// with [`AttackCommand::add_hit`] and finish with [`dispose_context`]. No `CreatureAttacked`
/// history entry is recorded (only `Execute` records one).
pub fn create_context(cx: &mut Cx, card_source: CardUid) -> R<AttackCommand> {
    let mut context = attack(Dec::ZERO).from_card(card_source).targeting_all_opponents(cx.g);
    // The attacker is the card's owner (listeners such as Vigor compare it).
    context.resolve_attacker(cx.g);
    context.assign_serial(cx);
    hook::before_attack(cx, &context)?;
    Ok(context)
}

/// `AttackContext.DisposeAsync()` (the end of the `await using` scope): `Hook.AfterAttack`.
pub fn dispose_context(cx: &mut Cx, mut context: AttackCommand) -> R<AttackCommand> {
    hook::after_attack(cx, &mut context)?;
    Ok(context)
}

impl AttackCommand {
    /// `AttackContext.AddHit(results)`: `IncrementHitsInternal()` + `AddResultsInternal(results)`.
    pub fn add_hit(&mut self, results: Vec<DamageResult>) {
        self.increment_hits_internal();
        self.results.push(results);
    }

    /// Replaces `FromCard`'s stand-in attacker by the card owner's creature.
    fn resolve_attacker(&mut self, g: &Game) {
        if self.attacker_is_card_owner {
            if let Some(ModelRef::Card(c)) = self.model_source {
                self.attacker = Some(g.card(c).owner.creature());
            }
            self.attacker_is_card_owner = false;
        }
    }

    /// See the `serial` field: 0 until the command has been announced with `Hook.BeforeAttack`.
    pub fn serial(&self) -> u32 {
        self.serial
    }
    fn assign_serial(&mut self, cx: &mut Cx) {
        let c = cx.combat_mut();
        c.last_attack_serial += 1;
        self.serial = c.last_attack_serial;
    }

    pub fn is_single_targeted(&self) -> bool {
        self.single_target.is_some()
    }
    pub fn is_multi_targeted(&self) -> bool {
        self.multi_targeted
    }
    /// The card this attack comes from, if any.
    pub fn card_source(&self) -> Option<CardUid> {
        match self.model_source {
            Some(ModelRef::Card(c)) => Some(c),
            _ => None,
        }
    }
    pub fn hit_count(&self) -> i32 {
        self.hit_count
    }
    /// All results flattened (`Results.SelectMany`).
    pub fn all_results(&self) -> impl Iterator<Item = &DamageResult> {
        self.results.iter().flatten()
    }

    /// `FromCard(card)`: the attacker is the card's owner.
    pub fn from_card(mut self, card: CardUid) -> Self {
        assert!(self.attacker.is_none(), "Attacker has already been set.");
        // A player creature: right for the side-based targeting below; the creature itself is
        // resolved in `execute`.
        self.attacker = Some(CreatureId::PLAYER);
        self.attacker_is_card_owner = true;
        self.model_source = Some(ModelRef::Card(card));
        self.source = SourceType::Card;
        self
    }

    /// `FromOsty(osty, card)`
    pub fn from_osty(mut self, osty: CreatureId, card: CardUid) -> Self {
        self.attacker = Some(osty);
        self.model_source = Some(ModelRef::Card(card));
        self.source = SourceType::Card;
        self
    }

    /// `FromMonster(monster)`: targets all of the monster's opponents.
    pub fn from_monster(mut self, monster: CreatureId) -> Self {
        assert!(self.attacker.is_none(), "Attacker has already been set.");
        self.attacker = Some(monster);
        self.source = SourceType::Monster;
        self.targeting_all_opponents_of_side(CombatSide::Enemy)
    }

    /// `Targeting(target)`
    pub fn targeting(mut self, g: &Game, target: CreatureId) -> Self {
        assert!(self.single_target.is_none() && !self.multi_targeted, "Targets already set.");
        self.single_target = Some(target);
        self.target_side = g.creature(target).side;
        self
    }

    fn targeting_all_opponents_of_side(mut self, attacker_side: CombatSide) -> Self {
        assert!(self.single_target.is_none() && !self.multi_targeted, "Targets already set.");
        assert!(self.attacker.is_some(), "We require an attacker to be able to grab its opponents");
        self.multi_targeted = true;
        self.target_side = if attacker_side == CombatSide::Enemy { CombatSide::Player } else { CombatSide::Enemy };
        self
    }

    /// `TargetingAllOpponents(combatState)`
    pub fn targeting_all_opponents(self, g: &Game) -> Self {
        let side = g.creature(self.attacker.expect("attacker")).side;
        self.targeting_all_opponents_of_side(side)
    }

    /// `TargetingRandomOpponents(combatState, allowDuplicates)`
    pub fn targeting_random_opponents(mut self, allow_duplicates: bool) -> Self {
        assert!(self.single_target.is_none() && !self.multi_targeted, "Targets already set.");
        assert!(self.attacker.is_some(), "We require an attacker to be able to grab its opponents");
        self.multi_targeted = true;
        self.is_randomly_targeted = true;
        self.allow_duplicates = allow_duplicates;
        self
    }

    /// `Unpowered()`
    pub fn unpowered(mut self) -> Self {
        self.damage_props |= ValueProp::UNPOWERED;
        self
    }

    /// `WithHitCount(n)`
    pub fn with_hit_count(mut self, n: i32) -> Self {
        self.hit_count = n;
        self
    }

    /// `IncrementHitsInternal()`
    pub fn increment_hits_internal(&mut self) {
        self.hit_count += 1;
    }

    fn possible_targets(&self, g: &Game) -> Vec<CreatureId> {
        if let Some(t) = self.single_target {
            return vec![t];
        }
        assert!(self.multi_targeted, "No targets set, a Targeting method must be called before Execute");
        if self.source == SourceType::Monster {
            return g.player_creatures();
        }
        g.opponents_of(self.attacker.expect("attacker"))
    }

    /// `Execute(choiceContext)`
    pub fn execute(mut self, cx: &mut Cx) -> R<AttackCommand> {
        self.resolve_attacker(cx.g);
        let attacker = self.attacker.expect("No attacker set.");
        if hook::is_over_or_ending(cx.g) {
            return Ok(self);
        }
        if cx.is_dead(attacker) {
            return Ok(self);
        }
        assert!(self.is_single_targeted() || self.is_multi_targeted(), "No targets set.");
        self.assign_serial(cx);
        hook::before_attack(cx, &self)?;
        let attack_count = hook::modify_attack_hit_count(cx.g, &self, self.hit_count);
        for _ in 0..attack_count {
            if cx.is_dead(attacker) {
                break;
            }
            let mut valid: Vec<CreatureId> = self.possible_targets(cx.g).into_iter().filter(|&c| cx.is_alive(c)).collect();
            if valid.is_empty() {
                break;
            }
            let single: Option<CreatureId> = if !self.is_randomly_targeted {
                if valid.len() == 1 {
                    Some(valid[0])
                } else {
                    None
                }
            } else {
                if !self.allow_duplicates {
                    valid.retain(|c| self.all_results().all(|r| r.receiver != *c));
                    assert!(!valid.is_empty(), "No valid targets for attack with duplicates disallowed.");
                }
                cx.rng(Stream::CombatTargets).next_item(&valid)
            };
            let amount = match self.calculated {
                None => self.damage_per_hit,
                Some((card, key)) => vars::calculate(cx.g, card, key, single),
            };
            let targets: Vec<CreatureId> = match single {
                Some(t) => vec![t],
                None => valid,
            };
            let card = self.card_source();
            let res = creature::damage(cx, &targets, amount, self.damage_props, Some(attacker), card)?;
            self.results.push(res);
        }
        let all: Vec<DamageResult> = self.all_results().copied().collect();
        let (results_start, results_len) = {
            let h = &mut cx.combat_mut().history;
            let start = h.attack_results.len() as u32;
            h.attack_results.extend_from_slice(&all);
            (start, all.len() as u32)
        };
        cx.history_add(Some(attacker), HistoryKind::CreatureAttacked { attacker: Some(attacker), results_start, results_len });
        hook::after_attack(cx, &mut self)?;
        Ok(self)
    }
}
