//! Headless Slay the Spire 2 engine core: state, execution kernel, hooks, commands and
//! combat flow. Content (cards, relics, monsters, ...) lives in sibling crates and is
//! reached through [`registry`].

pub mod api;
pub mod card;
pub mod cmd;
pub mod combat;
pub mod dispatch;
pub mod dotnet;
pub mod exec;
pub mod factory;
pub mod gen;
pub mod coverage;
pub mod hooks;
pub mod invariants;
pub mod map;
pub mod monster;
pub mod orbs;
pub mod potion;
pub mod query;
pub mod registry;
pub mod run;
pub mod shared;
pub mod state;
pub mod types;
pub mod vars;
pub mod view;

/// Everything content code normally needs.
pub mod prelude {
    pub use crate::card;
    pub use crate::cmd::card_select::Prefs;
    pub use crate::cmd::{
        attack as DamageCmd, card as CardCmd, card_pile as CardPileCmd, card_select as CardSelectCmd, creature as CreatureCmd, forge as ForgeCmd,
        osty as OstyCmd, player as PlayerCmd, power as PowerCmd, relic as RelicCmd,
    };
    pub use crate::factory as CardFactory;
    pub use crate::orbs as OrbCmd;
    pub use crate::potion as PotionCmd;
    pub use crate::combat;
    pub use crate::dec;
    pub use crate::dispatch as hook;
    pub use crate::dotnet::{Dec, Rng};
    pub use crate::exec::{Cx, R};
    pub use crate::gen::*;
    pub use crate::graph;
    pub use crate::temporary_power;
    pub use crate::hooks;
    pub use crate::hooks::{AutoPlayType, Hooks, RoomInfo};
    pub use crate::monster::{self, Amt, GraphBuilder, Intent, MoveFn, MoveGraph, Weight};
    pub use crate::exec::{ChoiceRequest, Prompt, SelectKind};
    pub use crate::registry::*;
    pub use crate::shared;
    pub use crate::run::{self, event, event::EventOption, odds, relic_bag, rest, rest::RestOption, rewards, shop, shop::ShopEntryInfo};
    pub use crate::run::types::{CardCreationFlags, CardCreationOptions, CardCreationSource, CardFilter, CardRarityOddsType, CardReward, CardRewardAlt, Reward, RngSel};
    pub use crate::exec::ChoiceItem;
    pub use crate::state::*;
    pub use crate::types::*;
    pub use crate::vars;
}
