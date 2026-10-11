// PORT-STATUS: stub
//! `DecimillipedeSegmentBack` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/DecimillipedeSegmentBack.cs`
//
// Hooks inherited from DecimillipedeSegment: AfterDeath
// Other overrides: SegmentAttack
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class DecimillipedeSegmentBack : DecimillipedeSegment
// {
//     public override void SegmentAttack()
//     {
//         Creature.GetCreatureNode()?.GetSpecialNode<NDecimillipedeSegmentDriver>("%Visuals/SegmentDriver")?.AttackShake();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DecimillipedeSegmentBack;

impl Hooks<CreatureId> for DecimillipedeSegmentBack {}

impl MonsterBehavior for DecimillipedeSegmentBack {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
