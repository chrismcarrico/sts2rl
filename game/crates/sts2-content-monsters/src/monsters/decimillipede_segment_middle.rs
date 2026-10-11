// PORT-STATUS: done
//! `DecimillipedeSegmentMiddle` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/DecimillipedeSegmentMiddle.cs`
//
// Hooks inherited from DecimillipedeSegment: AfterDeath
// Other overrides: SegmentAttack
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class DecimillipedeSegmentMiddle : DecimillipedeSegment
// {
//     public override void SegmentAttack()
//     {
//         NCreature creatureNode = Creature.GetCreatureNode();
//         creatureNode?.GetSpecialNode<NDecimillipedeSegmentDriver>("%Visuals/RightSegmentDriver")?.AttackShake();
//         creatureNode?.GetSpecialNode<NDecimillipedeSegmentDriver>("%Visuals/LeftSegmentDriver")?.AttackShake();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_hive::{segment_after_added_to_room, segment_graph};

pub struct DecimillipedeSegmentMiddle;

// Everything but the presentation-only `SegmentAttack()` comes from the abstract base
// `DecimillipedeSegment`, ported in `helpers_monsters_hive.rs`.

// DROPPED(AfterDeath): phobia-mode texture swap.
impl Hooks<CreatureId> for DecimillipedeSegmentMiddle {}

impl MonsterBehavior for DecimillipedeSegmentMiddle {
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
