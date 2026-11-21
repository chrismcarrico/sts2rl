// PORT-STATUS: done
//! `ArtOfWar` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ArtOfWar.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd, AfterEnergyReset, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ArtOfWar : RelicModel
// {
//     private bool _anyAttacksPlayedLastTurn;
//     private bool _anyAttacksPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     private bool AnyAttacksPlayedLastTurn
//     {
//         get
//         {
//             return _anyAttacksPlayedLastTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _anyAttacksPlayedLastTurn = value;
//         }
//     }
//     private bool AnyAttacksPlayedThisTurn
//     {
//         get
//         {
//             return _anyAttacksPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _anyAttacksPlayedThisTurn = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (Owner != cardPlay.Card.Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         if (AnyAttacksPlayedLastTurn)
//         {
//             return Task.CompletedTask;
//         }
//         Status = RelicStatus.Normal;
//         AnyAttacksPlayedThisTurn = true;
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         AnyAttacksPlayedLastTurn = AnyAttacksPlayedThisTurn;
//         AnyAttacksPlayedThisTurn = false;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player != Owner)
//         {
//             return;
//         }
//         Status = RelicStatus.Active;
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             if (!AnyAttacksPlayedLastTurn)
//             {
//                 Flash();
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             }
//             AnyAttacksPlayedLastTurn = false;
//             AnyAttacksPlayedThisTurn = false;
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         AnyAttacksPlayedLastTurn = false;
//         AnyAttacksPlayedThisTurn = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ArtOfWar;

/// `_anyAttacksPlayedLastTurn`
const LAST_TURN: usize = 0;
/// `_anyAttacksPlayedThisTurn`
const THIS_TURN: usize = 1;

hooks! { impl Hooks<RelicRef> for ArtOfWar {
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (Owner != cardPlay.Card.Owner) return;`
        if cx.owner(me) != cx.card(play.card).owner {
            return Ok(());
        }
        if !hook::in_progress(cx.g) {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Attack {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[LAST_TURN] != 0 {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[THIS_TURN] = 1;
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        let r = cx.relic_mut(me).unwrap();
        r.state[LAST_TURN] = r.state[THIS_TURN];
        r.state[THIS_TURN] = 0;
        Ok(())
    }

    fn after_energy_reset(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.combat().turn_number > 1 {
            if cx.relic(me).unwrap().state[LAST_TURN] == 0 {
                let energy = cx.relic_var(RelicId::ArtOfWar, Var::Energy);
                PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
            }
            let r = cx.relic_mut(me).unwrap();
            r.state[LAST_TURN] = 0;
            r.state[THIS_TURN] = 0;
        }
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        let r = cx.relic_mut(me).unwrap();
        r.state[LAST_TURN] = 0;
        r.state[THIS_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for ArtOfWar {}
