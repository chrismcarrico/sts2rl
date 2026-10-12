//! Plain enums and static-definition structs shared by the engine and generated tables.

use bitflags::bitflags;
use serde::{Deserialize, Serialize};

use crate::dotnet::Dec;
use crate::gen::*;

macro_rules! plain_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum $name { $($v),* }
    };
}

plain_enum!(CardType { None, Attack, Skill, Power, Status, Curse, Quest });
plain_enum!(CardRarity { None, Basic, Common, Uncommon, Rare, Ancient, Event, Token, Status, Curse, Quest });
plain_enum!(TargetType { None, Self_, AnyEnemy, AllEnemies, RandomEnemy, AnyPlayer, AnyAlly, AllAllies, TargetedNoCreature, Osty });
plain_enum!(MpConstraint { None, MultiplayerOnly, SingleplayerOnly });
plain_enum!(OrbEvokeType { None, Front, All });
plain_enum!(PowerType { None, Buff, Debuff });
plain_enum!(PowerStackType { None, Counter, Single });
plain_enum!(PowerInstanceType { None, Instanced, InstancedPerApplier });
plain_enum!(
    /// Abstract base a power inherits behaviour from (the three `Temporary*Power` families).
    PowerBase { None, TemporaryStrength, TemporaryDexterity, TemporaryFocus }
);
plain_enum!(RelicRarity { None, Starter, Common, Uncommon, Rare, Shop, Event, Ancient });
plain_enum!(PotionRarity { None, Common, Uncommon, Rare, Event, Token });
plain_enum!(PotionUsage { None, CombatOnly, AnyTime, Automatic });
plain_enum!(RoomType { Unassigned, Monster, Elite, Boss, Treasure, Shop, Event, RestSite, Map });
plain_enum!(EncounterTag {
    None, Burrower, Chomper, Nibbit, Shrinker, Slimes, Thieves, Workers, Crawler, Mushroom, Knights, Scrolls, Seapunk, Slugs,
    Exoskeletons
});
plain_enum!(
    /// `AscensionLevel`; the discriminant is the level number.
    Ascension {
        None, SwarmingElites, WearyTraveler, Poverty, TightBelt, AscendersBane, Inflation, Scarcity, ToughEnemies, DeadlyEnemies,
        DoubleBoss
    }
);
plain_enum!(PileType { None, Draw, Hand, Discard, Exhaust, Play, Deck });
impl PileType {
    pub fn is_combat_pile(self) -> bool {
        matches!(self, PileType::Draw | PileType::Hand | PileType::Discard | PileType::Exhaust | PileType::Play)
    }
}
plain_enum!(CardPilePosition { None, Bottom, Top, Random });
plain_enum!(CombatSide { None, Player, Enemy });
impl CombatSide {
    pub fn opposite(self) -> CombatSide {
        match self {
            CombatSide::Player => CombatSide::Enemy,
            CombatSide::Enemy => CombatSide::Player,
            CombatSide::None => CombatSide::None,
        }
    }
}
plain_enum!(VarKind {
    Dynamic, Damage, Block, Cards, Energy, Power, CalculationBase, CalculationExtra, ExtraDamage, CalculatedDamage,
    CalculatedBlock, Calculated, Repeat, String, Heal, Stars, MaxHp, Summon, Gold, HpLoss, Forge, OstyDamage, Int, Bool,
    IfUpgraded
});
plain_enum!(MoveRepeatType { CanRepeatForever, CanRepeatXTimes, CannotRepeat, UseOnlyOnce });

bitflags! {
    /// `ValueProp`
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
    pub struct ValueProp: u8 {
        const UNBLOCKABLE = 2;
        const UNPOWERED = 4;
        const MOVE = 8;
        const SKIP_HURT_ANIM = 16;
    }
}
impl ValueProp {
    /// `IsPoweredAttack()`: a move that is not unpowered.
    #[inline]
    pub fn is_powered_attack(self) -> bool {
        self.contains(ValueProp::MOVE) && !self.contains(ValueProp::UNPOWERED)
    }
    /// `IsPoweredCardOrMonsterMoveBlock()`
    #[inline]
    pub fn is_powered_card_or_monster_move_block(self) -> bool {
        self.contains(ValueProp::MOVE) && !self.contains(ValueProp::UNPOWERED)
    }
    /// `IsCardOrMonsterMove()`
    #[inline]
    pub fn is_card_or_monster_move(self) -> bool {
        self.contains(ValueProp::MOVE)
    }
}

bitflags! {
    /// Set of `CardKeyword`.
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
    pub struct Keywords: u8 {
        const EXHAUST = 1;
        const ETHEREAL = 2;
        const INNATE = 4;
        const UNPLAYABLE = 8;
        const RETAIN = 16;
        const SLY = 32;
        const ETERNAL = 64;
    }
}

bitflags! {
    /// Set of `CardTag`.
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
    pub struct Tags: u8 {
        const STRIKE = 1;
        const DEFEND = 2;
        const MINION = 4;
        const OSTY_ATTACK = 8;
        const SHIV = 16;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VarDef {
    pub key: Var,
    pub kind: VarKind,
    pub base: Dec,
    pub props: ValueProp,
    pub from_osty: bool,
    /// `PowerVar<T>`'s power.
    pub power: Option<PowerId>,
}

#[derive(Debug)]
pub struct CardDef {
    pub id: CardId,
    pub cost: i8,
    pub cost_x: bool,
    pub ty: CardType,
    pub rarity: CardRarity,
    pub target: TargetType,
    pub keywords: Keywords,
    pub tags: Tags,
    pub star_cost: i8,
    pub star_x: bool,
    pub max_upgrade: u8,
    pub pool: Option<CardPoolId>,
    /// `VisualCardPool` (`Pool` unless the class overrides it).
    pub visual_pool: Option<CardPoolId>,
    pub mp: MpConstraint,
    pub gen_in_combat: bool,
    /// `CanBeGeneratedByModifiers`
    pub can_be_generated_by_modifiers: bool,
    pub gains_block: bool,
    pub turn_end_in_hand: bool,
    pub orb_evoke: OrbEvokeType,
    pub vars: &'static [VarDef],
    pub up_vars: &'static [(Var, Dec)],
    pub up_cost: i8,
    pub up_kw_add: Keywords,
    pub up_kw_remove: Keywords,
}

#[derive(Debug)]
pub struct PowerDef {
    pub id: PowerId,
    pub ty: PowerType,
    pub stack: PowerStackType,
    pub instance: PowerInstanceType,
    pub allow_negative: bool,
    pub secondary_enemy: bool,
    pub base: PowerBase,
    pub vars: &'static [VarDef],
}

#[derive(Debug)]
pub struct RelicDef {
    pub id: RelicId,
    pub rarity: RelicRarity,
    pub pool: Option<RelicPoolId>,
    pub allowed_in_shops: bool,
    pub upon_pickup: bool,
    pub stackable: bool,
    /// `AddsPet`
    pub adds_pet: bool,
    /// `SpawnsPets`
    pub spawns_pets: bool,
    /// `MerchantCost` override, or -1 for the rarity default.
    pub merchant_cost: i32,
    pub vars: &'static [VarDef],
}

#[derive(Debug)]
pub struct PotionDef {
    pub id: PotionId,
    pub rarity: PotionRarity,
    pub usage: PotionUsage,
    pub target: TargetType,
    pub gen_in_combat: bool,
    pub pool: Option<PotionPoolId>,
    pub vars: &'static [VarDef],
}

/// `AscensionHelper.GetValueIfAscension(level, asc, base)`.
#[derive(Clone, Copy, Debug)]
pub struct AscValue {
    pub level: Ascension,
    pub asc: i32,
    pub base: i32,
}
impl AscValue {
    pub const fn new(level: Ascension, asc: i32, base: i32) -> AscValue {
        AscValue { level, asc, base }
    }
    pub const fn flat(v: i32) -> AscValue {
        AscValue { level: Ascension::None, asc: v, base: v }
    }
    #[inline]
    pub fn get(self, ascension: u8) -> i32 {
        if self.level != Ascension::None && ascension >= self.level as u8 {
            self.asc
        } else {
            self.base
        }
    }
}

#[derive(Debug)]
pub struct MonsterDef {
    pub id: MonsterId,
    pub min_hp: AscValue,
    pub max_hp: AscValue,
}

#[derive(Debug)]
pub struct EncounterDef {
    pub id: EncounterId,
    pub room: RoomType,
    pub is_weak: bool,
    pub tags: &'static [EncounterTag],
    pub slots: &'static [&'static str],
}

#[derive(Debug)]
pub struct EnchantmentDef {
    pub id: EnchantmentId,
    pub stackable: bool,
    pub show_amount: bool,
    pub extra_text: bool,
    pub vars: &'static [VarDef],
}

#[derive(Debug)]
pub struct AfflictionDef {
    pub id: AfflictionId,
    pub stackable: bool,
    pub extra_text: bool,
    pub can_afflict_unplayable: bool,
}

#[derive(Debug)]
pub struct CharacterDef {
    pub id: CharacterId,
    pub hp: i32,
    pub gold: i32,
    pub max_energy: i32,
    pub orb_slots: i32,
    pub deck: &'static [CardId],
    pub relics: &'static [RelicId],
    pub card_pool: Option<CardPoolId>,
    pub relic_pool: Option<RelicPoolId>,
    pub potion_pool: Option<PotionPoolId>,
}

impl CardId {
    #[inline]
    pub fn def(self) -> &'static CardDef {
        &CARDS[self as usize]
    }
}
impl PowerId {
    #[inline]
    pub fn def(self) -> &'static PowerDef {
        &POWERS[self as usize]
    }
}
impl RelicId {
    #[inline]
    pub fn def(self) -> &'static RelicDef {
        &RELICS[self as usize]
    }
}
impl PotionId {
    #[inline]
    pub fn def(self) -> &'static PotionDef {
        &POTIONS[self as usize]
    }
}
impl MonsterId {
    #[inline]
    pub fn def(self) -> &'static MonsterDef {
        &MONSTERS[self as usize]
    }
}
impl EncounterId {
    #[inline]
    pub fn def(self) -> &'static EncounterDef {
        &ENCOUNTERS[self as usize]
    }
}
impl EnchantmentId {
    #[inline]
    pub fn def(self) -> &'static EnchantmentDef {
        &ENCHANTMENTS[self as usize]
    }
}
impl AfflictionId {
    #[inline]
    pub fn def(self) -> &'static AfflictionDef {
        &AFFLICTIONS[self as usize]
    }
}
impl CharacterId {
    #[inline]
    pub fn def(self) -> &'static CharacterDef {
        &CHARACTERS[self as usize]
    }
}

/// `HpDisplay`
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum HpDisplay {
    #[default]
    Normal,
    InfiniteWithNumbers,
    InfiniteWithoutNumbers,
}
impl HpDisplay {
    /// `HpDisplayExtensions.IsInfinite`
    pub fn is_infinite(self) -> bool {
        self != HpDisplay::Normal
    }
}
