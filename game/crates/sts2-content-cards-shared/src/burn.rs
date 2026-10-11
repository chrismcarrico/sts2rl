// PORT-STATUS: done
//! `Burn` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Burn.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, ExtraRunAssetPaths, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Burn : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(2m, ValueProp.Unpowered | ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public override bool HasTurnEndInHandEffect => true;
//     protected override IEnumerable<string> ExtraRunAssetPaths => NGroundFireVfx.AssetPaths;
//     public Burn()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NGroundFireVfx.Create(Owner.Creature));
//         SfxCmd.Play("event:/sfx/characters/attack_fire");
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.Damage, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Burn;

impl Hooks<CardUid> for Burn {}

impl CardBehavior for Burn {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        crate::helpers_cards_shared::damage_self_var(cx, me, Var::Damage)
    }
}
