// PORT-STATUS: stub
//! `Omnislice` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Omnislice.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Omnislice : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(8m, ValueProp.Move));
//     public Omnislice()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await using AttackContext context = await AttackCommand.CreateContextAsync(CombatState, choiceContext, this);
//         List<DamageResult> list = (await CreatureCmd.Damage(choiceContext, cardPlay.Target, DynamicVars.Damage.BaseValue, ValueProp.Move, this)).ToList();
//         context.AddHit(list);
//         DamageResult damageResult = list.FirstOrDefault();
//         if (damageResult != null)
//         {
//             List<Creature> list2 = (from e in CombatState.GetTeammatesOf(damageResult.Receiver).Except(new _003C_003Ez__ReadOnlySingleElementList<Creature>(cardPlay.Target))
//                 where e.IsHittable
//                 select e).ToList();
//             if (list2.Count != 0)
//             {
//                 AttackContext attackContext = context;
//                 attackContext.AddHit(await CreatureCmd.Damage(choiceContext, list2, damageResult.TotalDamage + damageResult.OverkillDamage, ValueProp.Unpowered | ValueProp.Move, Owner.Creature, this));
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Omnislice;

impl Hooks<CardUid> for Omnislice {}

impl CardBehavior for Omnislice {
    fn ported(&self) -> bool {
        false
    }
}
