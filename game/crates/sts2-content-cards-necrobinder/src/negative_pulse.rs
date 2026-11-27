// PORT-STATUS: done
//! `NegativePulse` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/NegativePulse.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class NegativePulse : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(5m, ValueProp.Move),
//         new PowerVar<DoomPower>(7m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public NegativePulse()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<DoomPower>(choiceContext, hittableEnemy, DynamicVars.Doom.BaseValue, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(1m);
//         DynamicVars.Doom.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NegativePulse;

impl Hooks<CardUid> for NegativePulse {}

impl CardBehavior for NegativePulse {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        for enemy in cx.hittable_enemies() {
            PowerCmd::apply(cx, PowerId::DoomPower, enemy, cx.card(me).var(Var::DoomPower), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
