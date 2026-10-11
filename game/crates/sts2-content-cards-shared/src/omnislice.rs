// PORT-STATUS: done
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
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let owner = cx.player_creature();
        // `AttackCommand.CreateContextAsync(CombatState, ctx, this)`:
        // `new AttackCommand(0m).FromCard(this).TargetingAllOpponents(combatState)` + `Hook.BeforeAttack`.
        let mut context = DamageCmd::attack(Dec::ZERO).from_card(me).targeting_all_opponents(cx.g);
        hook::before_attack(cx, &context)?;
        let list = CreatureCmd::damage_one(cx, target, cx.card(me).var(Var::Damage), ValueProp::MOVE, Some(owner), Some(me))?;
        // context.AddHit(list): IncrementHitsInternal + AddResultsInternal
        context.increment_hits_internal();
        context.results.push(list.clone());
        if let Some(damage_result) = list.first() {
            let list2: Vec<CreatureId> =
                cx.teammates_of(damage_result.receiver).into_iter().filter(|&e| e != target).filter(|&e| cx.is_hittable(e)).collect();
            if !list2.is_empty() {
                let amount = Dec::from_i32(damage_result.total_damage() + damage_result.overkill_damage);
                let results = CreatureCmd::damage(cx, &list2, amount, ValueProp::UNPOWERED | ValueProp::MOVE, Some(owner), Some(me))?;
                context.increment_hits_internal();
                context.results.push(results);
            }
        }
        // `await using` disposal: `Hook.AfterAttack`.
        hook::after_attack(cx, &context)?;
        Ok(())
    }
}
