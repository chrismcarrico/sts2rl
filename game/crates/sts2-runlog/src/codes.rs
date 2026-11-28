//! Short text codes for engine actions, used in run documents.
//!
//! | action                              | code              |
//! |-------------------------------------|-------------------|
//! | `PlayCard { hand: 2, target: 5 }`   | `play:2>5`        |
//! | `PlayCard { hand: 2, target: None }`| `play:2`          |
//! | `UsePotion { slot: 0, target: 5 }`  | `potion:0>5`      |
//! | `DiscardPotion { slot: 1 }`         | `discard_potion:1`|
//! | `EndTurn`                           | `end_turn`        |
//! | `Select { idx: 3 }`                 | `select:3`        |
//! | `Deselect { idx: 3 }`               | `deselect:3`      |
//! | `Confirm` / `Skip`                  | `confirm` / `skip`|
//! | `Travel { col: 3, row: 4 }`         | `travel:3,4`      |

use sts2::{Action, CreatureId};

fn with_target(s: String, t: Option<CreatureId>) -> String {
    match t {
        Some(t) => format!("{s}>{}", t.0),
        None => s,
    }
}

pub fn encode(a: &Action) -> String {
    match *a {
        Action::PlayCard { hand, target } => with_target(format!("play:{hand}"), target),
        Action::UsePotion { slot, target } => with_target(format!("potion:{slot}"), target),
        Action::DiscardPotion { slot } => format!("discard_potion:{slot}"),
        Action::EndTurn => "end_turn".into(),
        Action::Select { idx } => format!("select:{idx}"),
        Action::Deselect { idx } => format!("deselect:{idx}"),
        Action::Confirm => "confirm".into(),
        Action::Skip => "skip".into(),
        Action::Travel { col, row } => format!("travel:{col},{row}"),
    }
}

pub fn decode(s: &str) -> Option<Action> {
    let (head, arg) = s.split_once(':').unwrap_or((s, ""));
    let (arg, target) = match arg.split_once('>') {
        Some((a, t)) => (a, Some(CreatureId(t.parse().ok()?))),
        None => (arg, None),
    };
    Some(match head {
        "play" => Action::PlayCard { hand: arg.parse().ok()?, target },
        "potion" => Action::UsePotion { slot: arg.parse().ok()?, target },
        "discard_potion" => Action::DiscardPotion { slot: arg.parse().ok()? },
        "end_turn" => Action::EndTurn,
        "select" => Action::Select { idx: arg.parse().ok()? },
        "deselect" => Action::Deselect { idx: arg.parse().ok()? },
        "confirm" => Action::Confirm,
        "skip" => Action::Skip,
        "travel" => {
            let (c, r) = arg.split_once(',')?;
            Action::Travel { col: c.parse().ok()?, row: r.parse().ok()? }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let all = [
            Action::PlayCard { hand: 2, target: Some(CreatureId(5)) },
            Action::PlayCard { hand: 0, target: None },
            Action::UsePotion { slot: 1, target: Some(CreatureId(0)) },
            Action::UsePotion { slot: 1, target: None },
            Action::DiscardPotion { slot: 2 },
            Action::EndTurn,
            Action::Select { idx: 12 },
            Action::Deselect { idx: 3 },
            Action::Confirm,
            Action::Skip,
            Action::Travel { col: 3, row: -1 },
        ];
        for a in all {
            assert_eq!(decode(&encode(&a)), Some(a), "{}", encode(&a));
        }
        assert_eq!(decode("bogus"), None);
    }
}
