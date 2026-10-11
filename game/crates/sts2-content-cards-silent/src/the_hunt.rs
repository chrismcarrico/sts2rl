// PORT-STATUS: stub
//! `TheHunt` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheHunt.cs`
//
// Other overrides: CanBeGeneratedInCombat, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheHunt : CardModel
// {
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Fatal));
//     public TheHunt()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         AbstractRoom currentRoom = CombatState.RunState.CurrentRoom;
//         if (currentRoom is CombatRoom combatRoom)
//         {
//             ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//             bool shouldTriggerFatal = cardPlay.Target.Powers.All((PowerModel p) => p.ShouldOwnerDeathTriggerFatal());
//             AttackCommand attackCommand = await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_slash")
//                 .Execute(choiceContext);
//             if (shouldTriggerFatal && attackCommand.Results.SelectMany((List<DamageResult> r) => r).Any((DamageResult r) => r.WasTargetKilled))
//             {
//                 combatRoom.AddExtraReward(Owner, new CardReward(CardCreationOptions.ForRoom(Owner, combatRoom.RoomType), 3, Owner));
//                 await PowerCmd.Apply<TheHuntPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheHunt;

impl Hooks<CardUid> for TheHunt {}

impl CardBehavior for TheHunt {
    fn ported(&self) -> bool {
        false
    }
}
