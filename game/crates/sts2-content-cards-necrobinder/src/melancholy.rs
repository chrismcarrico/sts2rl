// PORT-STATUS: done
//! `Melancholy` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Melancholy.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Melancholy : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(13m, ValueProp.Move),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public Melancholy()
//         : base(3, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented)
//         {
//             return Task.CompletedTask;
//         }
//         CardPile pile = Pile;
//         if (pile == null || !pile.IsCombatPile)
//         {
//             return Task.CompletedTask;
//         }
//         EnergyCost.AddThisCombat(-DynamicVars.Energy.IntValue);
//         return Task.CompletedTask;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Melancholy;

hooks! { impl Hooks<CardUid> for Melancholy {
    fn after_death(&self, cx: &mut Cx, me: CardUid, _creature: CreatureId, was_removal_prevented: bool) -> R {
        if was_removal_prevented {
            return Ok(());
        }
        if !cx.card(me).pile.is_combat_pile() {
            return Ok(());
        }
        let energy = cx.card(me).var_int(Var::Energy);
        cx.card_mut(me).cost.add_this_combat(-energy);
        Ok(())
    }
}}

impl CardBehavior for Melancholy {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        Ok(())
    }
}
