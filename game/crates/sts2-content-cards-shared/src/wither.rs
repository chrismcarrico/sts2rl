// PORT-STATUS: done
//! `Wither` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Wither.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, ExtraRunAssetPaths, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Wither : CardModel
// {
//     private int _fakeUpgradeLevel;
//     public override string Title
//     {
//         get
//         {
//             string title = base.Title;
//             if (FakeUpgradeLevel > 0)
//             {
//                 return $"{title}+{FakeUpgradeLevel}";
//             }
//             return title;
//         }
//     }
//     private int FakeUpgradeLevel
//     {
//         get
//         {
//             return _fakeUpgradeLevel;
//         }
//         set
//         {
//             AssertMutable();
//             _fakeUpgradeLevel = value;
//         }
//     }
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered | ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public override bool HasTurnEndInHandEffect => true;
//     protected override IEnumerable<string> ExtraRunAssetPaths => NGroundFireVfx.AssetPaths;
//     public Wither()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.Damage, this);
//     }
//     public void FakeUpgrade()
//     {
//         FakeUpgradeLevel++;
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Wither;

/// `_fakeUpgradeLevel` (only shown in the title).
pub const FAKE_UPGRADE_LEVEL: usize = 0;

impl Hooks<CardUid> for Wither {}

impl CardBehavior for Wither {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        crate::helpers_cards_shared::damage_self_var(cx, me, Var::Damage)
    }
}

/// `FakeUpgrade()`: called by the class that creates the card; callers in other crates do the same
/// two writes directly (`state[FAKE_UPGRADE_LEVEL] += 1`, `Damage += 3`).
pub fn fake_upgrade(g: &mut Game, me: CardUid) {
    let c = g.card_mut(me);
    c.state[FAKE_UPGRADE_LEVEL] += 1;
    c.add_var(Var::Damage, dec!(3));
}
