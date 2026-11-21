// PORT-STATUS: done
//! `Permafrost` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Permafrost.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Permafrost : RelicModel
// {
//     private bool _activatedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     private bool ActivatedThisCombat
//     {
//         get
//         {
//             return _activatedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _activatedThisCombat = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Unpowered));
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         ActivatedThisCombat = false;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (CombatManager.Instance.IsInProgress && cardPlay.Card.Owner == Owner && cardPlay.Card.Type == CardType.Power && !ActivatedThisCombat)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//             ActivatedThisCombat = true;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Permafrost;

/// `_activatedThisCombat`
const ACTIVATED_THIS_COMBAT: usize = 0;

hooks! { impl Hooks<RelicRef> for Permafrost {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if !room.is_combat {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[ACTIVATED_THIS_COMBAT] = 0;
        Ok(())
    }
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner`
        if hook::in_progress(cx.g) && cx.card(play.card).owner == cx.owner(me) && cx.card(play.card).ty() == CardType::Power && cx.relic(me).unwrap().state[ACTIVATED_THIS_COMBAT] == 0 {
            let def = RelicId::Permafrost.def().vars.iter().find(|v| v.key == Var::Block).expect("Block var");
            CreatureCmd::gain_block(cx, cx.owner_creature(me), def.base, def.props, None)?;
            cx.relic_mut(me).unwrap().state[ACTIVATED_THIS_COMBAT] = 1;
        }
        Ok(())
    }
}}

impl RelicBehavior for Permafrost {}
