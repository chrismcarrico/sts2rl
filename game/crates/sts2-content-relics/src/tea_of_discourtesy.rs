// PORT-STATUS: done
//! `TeaOfDiscourtesy` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TeaOfDiscourtesy.cs`
//
// Hooks overridden in C#: BeforeCombatStart
// Other overrides: Rarity, IsUsedUp, ShowCounter
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TeaOfDiscourtesy : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private const string _dazedCountKey = "DazedCount";
//     private int _combatsLeft = 1;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool IsUsedUp => CombatsLeft <= 0;
//     public override bool ShowCounter => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new HealVar(1m),
//         new DynamicVar("Combats", CombatsLeft),
//         new DynamicVar("DazedCount", 2m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Dazed>();
//     [SavedProperty]
//     private int CombatsLeft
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
//     public override async Task BeforeCombatStart()
//     {
//         if (CombatsLeft > 0)
//         {
//             await CardPileCmd.AddToCombatAndPreview<Dazed>(Owner.Creature, PileType.Draw, DynamicVars["DazedCount"].IntValue, Owner, CardPilePosition.Random);
//             CombatsLeft--;
//             Flash();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TeaOfDiscourtesy;

/// `1 - CombatsLeft` (`CombatsLeft` is a `[SavedProperty]` that starts at 1; stored as combats used so 0 is the initial state).
const COMBATS_USED: usize = 0;

fn combats_left(g: &Game, me: RelicRef) -> i32 {
    1 - g.relic(me).unwrap().state[COMBATS_USED]
}

hooks! { impl Hooks<RelicRef> for TeaOfDiscourtesy {
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        if combats_left(cx.g, me) > 0 {
            let count = cx.relic_var(RelicId::TeaOfDiscourtesy, Var::DazedCount).trunc_i32();
            CardPileCmd::add_to_combat_and_preview(cx, cx.owner(me), CardId::Dazed, PileType::Draw, count, true, CardPilePosition::Random)?;
            cx.relic_mut(me).unwrap().state[COMBATS_USED] += 1;
        }
        Ok(())
    }
}}

impl RelicBehavior for TeaOfDiscourtesy {
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        combats_left(g, me) <= 0
    }
}
