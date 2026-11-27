// PORT-STATUS: done
//! `WhisperingEarring` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WhisperingEarring.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, AfterAutoPrePlayPhaseEnteredLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WhisperingEarring : RelicModel
// {
//     public const int maxCardsToPlay = 13;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + DynamicVars.Energy.BaseValue;
//     }
//     public override async Task AfterAutoPrePlayPhaseEnteredLate(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner)
//         {
//             return;
//         }
//         ICombatState combatState = player.Creature.CombatState;
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return;
//         }
//         Flash();
//         bool flag;
//         {
//             int cardsPlayed = 0;
//             int startTurn = Owner.PlayerCombatState.TurnNumber;
//             for (; cardsPlayed < 13; cardsPlayed++)
//             {
//                 if (CombatManager.Instance.IsOverOrEnding)
//                 {
//                     break;
//                 }
//                 if (CombatManager.Instance.IsPlayerReadyToEndTurn(player))
//                 {
//                     break;
//                 }
//                 if (Owner.PlayerCombatState.TurnNumber != startTurn)
//                 {
//                     break;
//                 }
//                 CardPile pile = PileType.Hand.GetPile(Owner);
//                 CardModel card = pile.Cards.FirstOrDefault((CardModel c) => c.CanPlay());
//                 if (card == null)
//                 {
//                     break;
//                 }
//                 Creature target = GetTarget(card, combatState);
//                 await card.SpendResources();
//                 await CardCmd.AutoPlay(choiceContext, card, target, AutoPlayType.Default, skipXCapture: true);
//             }
//             flag = cardsPlayed >= 13;
//             if (cardsPlayed == 0)
//             {
//                 return;
//             }
//         }
//         LocString line = (flag ? new LocString("relics", "WHISPERING_EARRING.warning") : new LocString("relics", "WHISPERING_EARRING.approval"));
//         TalkCmd.Play(line, Owner.Creature, VfxColor.Purple);
//     }
//     private Creature? GetTarget(CardModel card, ICombatState combatState)
//     {
//         Rng combatTargets = Owner.RunState.Rng.CombatTargets;
//         return card.TargetType switch
//         {
//             TargetType.AnyEnemy => combatState.HittableEnemies.FirstOrDefault(),
//             TargetType.AnyAlly => combatTargets.NextItem(combatState.Allies.Where((Creature c) => c != null && c.IsAlive && c.IsPlayer && c != Owner.Creature)),
//             TargetType.AnyPlayer => Owner.Creature,
//             _ => null,
//         };
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WhisperingEarring;

/// `maxCardsToPlay`
const MAX_CARDS_TO_PLAY: i32 = 13;

/// `GetTarget(card, combatState)`
fn get_target(cx: &mut Cx, me: RelicRef, card: CardUid) -> Option<CreatureId> {
    let owner = cx.owner_creature(me);
    match card::target_type(cx.g, card) {
        TargetType::AnyEnemy => cx.hittable_enemies().first().copied(),
        TargetType::AnyAlly => {
            // MP: `combatState.Allies.Where(c => c.IsAlive && c.IsPlayer && c != Owner.Creature)`; `NextItem`
            // of an empty list (single player) draws nothing.
            let allies: Vec<CreatureId> = cx.combat().allies.iter().copied().filter(|&c| cx.is_alive(c) && cx.player_of(c).is_some() && c != owner).collect();
            cx.rng(Stream::CombatTargets).next_item(&allies)
        }
        TargetType::AnyPlayer => Some(owner),
        _ => None,
    }
}

hooks! { impl Hooks<RelicRef> for WhisperingEarring {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        amount + g.relic_var(RelicId::WhisperingEarring, Var::Energy)
    }
    fn after_auto_pre_play_phase_entered_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner) return;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.combat().turn_number > 1 {
            return Ok(());
        }
        let mut cards_played = 0;
        let start_turn = cx.combat().turn_number;
        while cards_played < MAX_CARDS_TO_PLAY {
            if hook::is_over_or_ending(cx.g) {
                break;
            }
            // `CombatManager.Instance.IsPlayerReadyToEndTurn(player)`
            if cx.pc(player).ready_to_end_turn {
                break;
            }
            if cx.combat().turn_number != start_turn {
                break;
            }
            // MP: `PileType.Hand.GetPile(Owner)`
            let hand: Vec<CardUid> = cx.pc(player).hand.clone();
            let Some(card) = hand.into_iter().find(|c| card::can_play(cx.g, *c)) else { break };
            let target = get_target(cx, me, card);
            card::spend_resources(cx, card)?;
            CardCmd::auto_play(cx, card, target, AutoPlayType::Default, true)?;
            cards_played += 1;
        }
        // DROPPED: the approval / warning speech bubble.
        Ok(())
    }
}}

impl RelicBehavior for WhisperingEarring {}
