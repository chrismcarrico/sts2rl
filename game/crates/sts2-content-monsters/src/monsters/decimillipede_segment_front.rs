// PORT-STATUS: done
//! `DecimillipedeSegmentFront` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/DecimillipedeSegmentFront.cs`
//
// Hooks inherited from DecimillipedeSegment: AfterDeath
// Other overrides: SegmentAttack
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class DecimillipedeSegmentFront : DecimillipedeSegment
// {
//     public override void SegmentAttack()
//     {
//         Creature.GetCreatureNode()?.GetSpecialNode<NDecimillipedeSegmentDriver>("%Visuals/SegmentDriver")?.AttackShake();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_hive::{segment_after_added_to_room, segment_graph};

pub struct DecimillipedeSegmentFront;

// Everything but the presentation-only `SegmentAttack()` comes from the abstract base
// `DecimillipedeSegment`, ported in `helpers_monsters_hive.rs`.

// DROPPED(AfterDeath): phobia-mode texture swap.
impl Hooks<CreatureId> for DecimillipedeSegmentFront {}

impl MonsterBehavior for DecimillipedeSegmentFront {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        segment_graph(g, me)
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        segment_after_added_to_room(cx, me)
    }

    fn should_disappear_from_doom(&self) -> bool {
        false
    }
}
