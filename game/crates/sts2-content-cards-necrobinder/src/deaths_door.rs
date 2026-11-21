// PORT-STATUS: done
//! `DeathsDoor` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DeathsDoor.cs`
//
// Other overrides: GainsBlock, ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DeathsDoor : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override bool ShouldGlowGoldInternal => WasDoomAppliedThisTurn;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(6m, ValueProp.Move),
//         new RepeatVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     private bool WasDoomAppliedThisTurn => CombatManager.Instance.History.Entries.OfType<PowerReceivedEntry>().Any((PowerReceivedEntry e) => e.HappenedThisTurn(CombatState) && e.Power is DoomPower && e.Applier == Owner.Creature);
//     public DeathsDoor()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         int blockGains = 1;
//         if (WasDoomAppliedThisTurn)
//         {
//             blockGains += DynamicVars.Repeat.IntValue;
//         }
//         for (int i = 0; i < blockGains; i++)
//         {
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DeathsDoor;

impl Hooks<CardUid> for DeathsDoor {}

/// `WasDoomAppliedThisTurn`
fn was_doom_applied_this_turn(g: &Game, me: CardUid) -> bool {
    // `e.Applier == Owner.Creature` (this card's owner)
    let owner = g.owner_creature(me);
    g.history().iter().any(|e| {
        e.happened_this_turn(g)
            && matches!(e.kind, HistoryKind::PowerReceived { power: PowerId::DoomPower, applier, .. } if applier == Some(owner))
    })
}

impl CardBehavior for DeathsDoor {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let mut block_gains = 1;
        if was_doom_applied_this_turn(cx.g, me) {
            block_gains += cx.card(me).var_int(Var::Repeat);
        }
        for _ in 0..block_gains {
            CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        }
        Ok(())
    }
}
