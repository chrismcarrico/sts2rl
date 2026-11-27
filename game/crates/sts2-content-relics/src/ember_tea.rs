// PORT-STATUS: done
//! `EmberTea` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/EmberTea.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity, IsUsedUp, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class EmberTea : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private int _combatsLeft = 5;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool IsUsedUp => CombatsLeft <= 0;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount => Math.Max(0, CombatsLeft);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Combats", CombatsLeft),
//         new PowerVar<StrengthPower>(2m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     [SavedProperty]
//     public int CombatsLeft
//     {
//         get
//         {
//             return _combatsLeft;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsLeft = value;
//             DynamicVars["Combats"].BaseValue = _combatsLeft;
//             InvokeDisplayAmountChanged();
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!IsUsedUp && room is CombatRoom)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, null, null);
//             CombatsLeft--;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EmberTea;

/// `_combatsLeft` is `INITIAL_COMBATS - state[COMBATS_USED]` (the field starts at 5, slots start at 0).
pub const COMBATS_USED: usize = 0;
const INITIAL_COMBATS: i32 = 5;

fn combats_left(g: &Game, me: RelicRef) -> i32 {
    INITIAL_COMBATS - g.relic(me).map_or(0, |r| r.state[COMBATS_USED])
}

hooks! { impl Hooks<RelicRef> for EmberTea {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if combats_left(cx.g, me) > 0 && room.is_combat {
            let strength = cx.relic_var(RelicId::EmberTea, Var::StrengthPower);
            PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(me), strength, None, None)?;
            cx.relic_mut(me).expect("relic").state[COMBATS_USED] += 1;
        }
        Ok(())
    }
}}

impl RelicBehavior for EmberTea {
    /// `DynamicVars["Combats"].BaseValue = _combatsLeft`
    fn text_vars(&self, _g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        vec![("Combats", sts2_core::view::TextVar::Int(INITIAL_COMBATS - inst.map_or(0, |r| r.state[COMBATS_USED])))]
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        combats_left(g, me) <= 0
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(combats_left(g, me).max(0))
    }
}
