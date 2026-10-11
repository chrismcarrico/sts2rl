// PORT-STATUS: stub
//! `TheScythe` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheScythe.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade, AfterDowngraded
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheScythe : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private const int _baseDamage = 13;
//     private int _currentDamage = 13;
//     private int _increasedDamage;
//     [SavedProperty]
//     public int CurrentDamage
//     {
//         get
//         {
//             return _currentDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _currentDamage = value;
//             DynamicVars.Damage.BaseValue = _currentDamage;
//         }
//     }
//     [SavedProperty]
//     public int IncreasedDamage
//     {
//         get
//         {
//             return _increasedDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _increasedDamage = value;
//         }
//     }
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(CurrentDamage, ValueProp.Move),
//         new IntVar("Increase", 4m)
//     });
//     public TheScythe()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         int intValue = DynamicVars["Increase"].IntValue;
//         BuffFromPlay(intValue);
//         (DeckVersion as TheScythe)?.BuffFromPlay(intValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Increase"].UpgradeValueBy(1m);
//     }
//     protected override void AfterDowngraded()
//     {
//         UpdateDamage();
//     }
//     private void BuffFromPlay(int extraDamage)
//     {
//         IncreasedDamage += extraDamage;
//         UpdateDamage();
//     }
//     private void UpdateDamage()
//     {
//         CurrentDamage = 13 + IncreasedDamage;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheScythe;

impl Hooks<CardUid> for TheScythe {}

impl CardBehavior for TheScythe {
    fn ported(&self) -> bool {
        false
    }
}
