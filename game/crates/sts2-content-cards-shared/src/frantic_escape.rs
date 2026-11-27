// PORT-STATUS: done
//! `FranticEscape` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FranticEscape.cs`
//
// Other overrides: MaxUpgradeLevel, CanBeGeneratedInCombat, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FranticEscape : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             SandpitPower sandpitPower = GetSandpitEnemy()?.GetPower<SandpitPower>();
//             if (sandpitPower == null)
//             {
//                 return new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<SandpitPower>());
//             }
//             return sandpitPower.HoverTips;
//         }
//     }
//     public override int MaxUpgradeLevel => 0;
//     public override bool CanBeGeneratedInCombat => false;
//     public FranticEscape()
//         : base(1, CardType.Status, CardRarity.Status, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         Creature sandpitEnemy = GetSandpitEnemy();
//         SandpitPower sandpitPower = sandpitEnemy?.Powers.OfType<SandpitPower>().FirstOrDefault((SandpitPower s) => s.Target == Owner.Creature);
//         if (sandpitPower != null)
//         {
//             await PowerCmd.ModifyAmount(choiceContext, sandpitPower, 1m, sandpitEnemy, this);
//         }
//         EnergyCost.AddThisCombat(1);
//     }
//     private Creature? GetSandpitEnemy()
//     {
//         return CombatState?.Enemies.FirstOrDefault((Creature c) => c.HasPower<SandpitPower>());
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FranticEscape;

impl Hooks<CardUid> for FranticEscape {}

impl CardBehavior for FranticEscape {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let player = cx.owner_creature(me);
        // GetSandpitEnemy()
        let sandpit_enemy = cx.enemies().into_iter().find(|&c| cx.has_power(c, PowerId::SandpitPower));
        let sandpit_power = sandpit_enemy
            .and_then(|e| cx.get_power_instances(e, PowerId::SandpitPower).into_iter().find(|&p| cx.power(p).target == Some(player)));
        if let Some(p) = sandpit_power {
            PowerCmd::modify_amount(cx, p, Dec::ONE, sandpit_enemy, Some(me))?;
        }
        cx.card_mut(me).cost.add_this_combat(1);
        Ok(())
    }
}
