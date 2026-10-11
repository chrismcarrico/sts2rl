// PORT-STATUS: stub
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

pub struct DecimillipedeSegmentMiddle;

impl Hooks<CreatureId> for DecimillipedeSegmentMiddle {}

impl MonsterBehavior for DecimillipedeSegmentMiddle {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
