// PORT-STATUS: stub
//! `HandOfGreed` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HandOfGreed.cs`
//
// Other overrides: CanBeGeneratedInCombat, OnUpgrade, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HandOfGreed : CardModel
// {
//     public const int goldAmount = 20;
//     private const string _goldKey = "Gold";
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(20m, ValueProp.Move),
//         new DynamicVar("Gold", 20m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Fatal));
//     public HandOfGreed()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//         DynamicVars["Gold"].UpgradeValueBy(5m);
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         bool shouldTriggerFatal = cardPlay.Target.Powers.All((PowerModel p) => p.ShouldOwnerDeathTriggerFatal());
//         Vector2? monsterPos = null;
//         if (TestMode.IsOff)
//         {
//             monsterPos = NCombatRoom.Instance.GetCreatureNode(cardPlay.Target)?.VfxSpawnPosition;
//         }
//         AttackCommand attackCommand = await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         if (shouldTriggerFatal && attackCommand.Results.SelectMany((List<DamageResult> r) => r).Any((DamageResult r) => r.WasTargetKilled))
//         {
//             if (monsterPos.HasValue)
//             {
//                 VfxCmd.PlayVfx(monsterPos.Value, "vfx/vfx_coin_explosion_regular", NCombatRoom.Instance?.CombatVfxContainer);
//             }
//             await PlayerCmd.GainGold(DynamicVars["Gold"].IntValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HandOfGreed;

impl Hooks<CardUid> for HandOfGreed {}

impl CardBehavior for HandOfGreed {
    fn ported(&self) -> bool {
        false
    }
}
