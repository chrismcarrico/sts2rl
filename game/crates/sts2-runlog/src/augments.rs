//! Augments: changes to a run's setup that are not part of the game, applied before the first
//! step (test settings such as a huge HP pool). A run document lists the augments it had, each
//! with the measures it makes incomparable, so readers can set those runs apart without knowing
//! every augment.
//!
//! To add one: a variant of [`AugmentSpec`], its line in [`KNOWN`], and its arms in `parse`,
//! `apply` and `record`.

use sts2::Sim;

use crate::schema::Augment;

/// The augments `--augment` applies: name, what `NAME=VALUE` takes, and what it does.
pub const KNOWN: &[(&str, &str, &str)] = &[("tanky", "HP (default 2000000)", "the players start with a huge HP pool, so weak policies reach the later acts")];

/// Augments that are recorded but applied by someone else (the RL environment), so `--augment`
/// and `replay` cannot apply them: name and what it means.
pub const RECORDED_ONLY: &[(&str, &str)] = &[(
    "scenario",
    "a staged fight (the RL environment's combat mode): params are its setup (character, deck, relics, HP, encounter); affects `run`, since there is no run around it",
)];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AugmentSpec {
    /// Every player's HP and max HP are set to `hp`.
    Tanky { hp: i32 },
}

fn known_list() -> String {
    KNOWN.iter().map(|(n, v, d)| format!("{n}[={v}]: {d}")).collect::<Vec<_>>().join("; ")
}

impl AugmentSpec {
    pub const TANKY_HP: i32 = 2_000_000;

    /// `NAME` or `NAME=VALUE`, as given to `--augment`.
    pub fn parse(s: &str) -> Result<AugmentSpec, String> {
        let (name, value) = match s.split_once('=') {
            Some((n, v)) => (n.trim(), Some(v.trim())),
            None => (s.trim(), None),
        };
        match name {
            "tanky" => {
                let hp = match value {
                    Some(v) => v.parse::<i32>().ok().filter(|&h| h > 0).ok_or_else(|| format!("tanky takes a positive HP, not {v:?}"))?,
                    None => Self::TANKY_HP,
                };
                Ok(AugmentSpec::Tanky { hp })
            }
            n if RECORDED_ONLY.iter().any(|(r, _)| *r == n) => Err(format!("augment {n:?} is applied by the RL environment, not by --augment")),
            _ => Err(format!("unknown augment {name:?}; known: {}", known_list())),
        }
    }

    /// Changes the fresh game, before the first step.
    pub fn apply(&self, sim: &mut Sim) {
        match *self {
            AugmentSpec::Tanky { hp } => sim.debug_set_player_hp(hp),
        }
    }

    /// How the run document describes it.
    pub fn record(&self) -> Augment {
        match *self {
            AugmentSpec::Tanky { hp } => Augment { name: "tanky".into(), params: Some(serde_json::json!({ "hp": hp })), affects: vec!["hp".into()] },
        }
    }

    /// The `--augment` spelling (what [`AugmentSpec::parse`] reads back).
    pub fn spec(&self) -> String {
        match *self {
            AugmentSpec::Tanky { hp } if hp == Self::TANKY_HP => "tanky".into(),
            AugmentSpec::Tanky { hp } => format!("tanky={hp}"),
        }
    }

    /// Back from a run document's record (replays).
    pub fn from_record(a: &Augment) -> Result<AugmentSpec, String> {
        match a.name.as_str() {
            "tanky" => {
                let hp = a.params.as_ref().and_then(|p| p.get("hp")).and_then(|h| h.as_i64()).unwrap_or(Self::TANKY_HP as i64);
                Ok(AugmentSpec::Tanky { hp: hp as i32 })
            }
            n if RECORDED_ONLY.iter().any(|(r, _)| *r == n) => Err(format!("augment {n:?} cannot be re-created here (it is applied by the RL environment)")),
            n => Err(format!("unknown augment {n:?} in the run document")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_round_trips() {
        assert_eq!(AugmentSpec::parse("tanky"), Ok(AugmentSpec::Tanky { hp: 2_000_000 }));
        assert_eq!(AugmentSpec::parse("tanky=500"), Ok(AugmentSpec::Tanky { hp: 500 }));
        assert!(AugmentSpec::parse("tanky=-1").is_err());
        let e = AugmentSpec::parse("bogus").unwrap_err();
        assert!(e.contains("tanky"), "{e}");
        for s in ["tanky", "tanky=500"] {
            let a = AugmentSpec::parse(s).unwrap();
            assert_eq!(AugmentSpec::parse(&a.spec()).unwrap(), a);
            assert_eq!(AugmentSpec::from_record(&a.record()).unwrap(), a);
        }
        assert_eq!(AugmentSpec::parse("tanky").unwrap().record().affects, vec!["hp".to_string()]);
    }
}
