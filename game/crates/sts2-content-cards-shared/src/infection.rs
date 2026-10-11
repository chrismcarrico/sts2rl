// PORT-STATUS: done
//! `Infection` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Infection.cs`
//
// Other overrides: MaxUpgradeLevel, HasBuiltInOverlay, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Infection : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override bool HasBuiltInOverlay => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered | ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public override bool HasTurnEndInHandEffect => true;
//     public Infection()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         VfxCmd.PlayOnCreatureCenter(Owner.Creature, "vfx/vfx_bloody_impact");
//         NWormyImpactVfx nWormyImpactVfx = NWormyImpactVfx.Create(Owner.Creature);
//         if (nWormyImpactVfx != null)
//         {
//             NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(nWormyImpactVfx);
//         }
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.Damage, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Infection;

impl Hooks<CardUid> for Infection {}

impl CardBehavior for Infection {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        crate::helpers_cards_shared::damage_self_var(cx, me, Var::Damage)
    }
}
