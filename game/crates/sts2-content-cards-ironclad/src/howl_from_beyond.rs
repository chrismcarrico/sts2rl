// PORT-STATUS: stub
//! `HowlFromBeyond` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HowlFromBeyond.cs`
//
// Hooks overridden in C#: AfterAutoPostPlayPhaseEntered
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HowlFromBeyond : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(16m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public HowlFromBeyond()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithAttackerAnim("Cast", Owner.Character.CastAnimDelay)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "heavy_attack.mp3")
//             .Execute(choiceContext);
//     }
//     public override async Task AfterAutoPostPlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         CardPile? pile = Pile;
//         if (pile != null && pile.Type == PileType.Exhaust && player == Owner)
//         {
//             await CardCmd.AutoPlay(choiceContext, this, null);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HowlFromBeyond;

impl Hooks<CardUid> for HowlFromBeyond {}

impl CardBehavior for HowlFromBeyond {
    fn ported(&self) -> bool {
        false
    }
}
