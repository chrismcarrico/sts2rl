// PORT-STATUS: done
//! `SweepingBeam` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SweepingBeam.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SweepingBeam : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(6m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     public SweepingBeam()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Attack", Owner.Character.AttackAnimDelay);
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithAttackerAnim("Cast", 0.5f)
//             .BeforeDamage(async () =>
//             {
//                 List<Creature> targets = CombatState.HittableEnemies.ToList();
//                 NSweepingBeamVfx nSweepingBeamVfx = NSweepingBeamVfx.Create(Owner.Creature, targets);
//                 if (nSweepingBeamVfx != null)
//                 {
//                     NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nSweepingBeamVfx);
//                     await Cmd.Wait(0.5f);
//                 }
//             })
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SweepingBeam;

impl Hooks<CardUid> for SweepingBeam {}

impl CardBehavior for SweepingBeam {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // DROPPED: `BeforeDamage`: only spawns the beam VFX.
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
