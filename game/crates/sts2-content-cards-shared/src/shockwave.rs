// PORT-STATUS: stub
//! `Shockwave` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Shockwave.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Shockwave : CardModel
// {
//     private const string _powerKey = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 3m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<WeakPower>(),
//         HoverTipFactory.FromPower<VulnerablePower>()
//     });
//     public Shockwave()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         VfxCmd.PlayOnCreatureCenter(Owner.Creature, "vfx/vfx_flying_slash");
//         int amount = DynamicVars["Power"].IntValue;
//         foreach (Creature enemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<WeakPower>(choiceContext, enemy, amount, Owner.Creature, this);
//             await PowerCmd.Apply<VulnerablePower>(choiceContext, enemy, amount, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Power"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Shockwave;

impl Hooks<CardUid> for Shockwave {}

impl CardBehavior for Shockwave {
    fn ported(&self) -> bool {
        false
    }
}
