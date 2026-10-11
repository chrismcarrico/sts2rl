// PORT-STATUS: stub
//! `Whirlwind` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Whirlwind.cs`
//
// Other overrides: HasEnergyCostX, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Whirlwind : CardModel
// {
//     private const string _whirlwindSfx = "event:/sfx/characters/ironclad/ironclad_whirlwind";
//     protected override bool HasEnergyCostX => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(5m, ValueProp.Move));
//     public Whirlwind()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         int num = ResolveEnergyXValue();
//         if (num > 0)
//         {
//             Color color = new Color("FFFFFF80");
//             double num2 = ((SaveManager.Instance.PrefsSave.FastMode == FastModeType.Fast) ? 0.2 : 0.3);
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NHorizontalLinesVfx.Create(color, 0.8 + (double)Mathf.Min(8, num) * num2));
//             SfxCmd.Play("event:/sfx/characters/ironclad/ironclad_whirlwind");
//             NRun.Instance?.GlobalUi.AddChildSafely(NSmokyVignetteVfx.Create(color, color));
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(num).FromCard(this)
//             .TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_giant_horizontal_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Whirlwind;

impl Hooks<CardUid> for Whirlwind {}

impl CardBehavior for Whirlwind {
    fn ported(&self) -> bool {
        false
    }
}
