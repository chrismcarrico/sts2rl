// PORT-STATUS: done
//! `Hyperbeam` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Hyperbeam.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Hyperbeam : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(28m, ValueProp.Move),
//         new PowerVar<FocusPower>(3m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<FocusPower>());
//     public Hyperbeam()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithAttackerAnim("Cast", 0.5f)
//             .BeforeDamage(async () =>
//             {
//                 List<Creature> enemies = CombatState.Enemies.Where((Creature e) => e.IsAlive).ToList();
//                 NHyperbeamVfx nHyperbeamVfx = NHyperbeamVfx.Create(Owner.Creature, enemies.Last());
//                 if (nHyperbeamVfx != null)
//                 {
//                     NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nHyperbeamVfx);
//                     await Cmd.Wait(0.5f);
//                 }
//                 foreach (Creature item in enemies)
//                 {
//                     NHyperbeamImpactVfx nHyperbeamImpactVfx = NHyperbeamImpactVfx.Create(Owner.Creature, item);
//                     if (nHyperbeamImpactVfx != null)
//                     {
//                         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nHyperbeamImpactVfx);
//                     }
//                 }
//             })
//             .Execute(choiceContext);
//         await PowerCmd.Apply<FocusPower>(choiceContext, Owner.Creature, -DynamicVars["FocusPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(8m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Hyperbeam;

impl Hooks<CardUid> for Hyperbeam {}

impl CardBehavior for Hyperbeam {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        // DROPPED: `BeforeDamage`: only spawns the beam VFX.
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        PowerCmd::apply(cx, PowerId::FocusPower, owner, -cx.card(me).var(Var::FocusPower), Some(owner), Some(me))?;
        Ok(())
    }
}
