// PORT-STATUS: blocked
//! `HellraiserPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HellraiserPower.cs`
//
// Hooks overridden in C#: AfterCardDrawnEarly, AfterSideTurnEnd, BeforeAttack
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HellraiserPower : PowerModel
// {
//     private class Data
//     {
//         public readonly HashSet<CardModel> autoPlayingCards = new HashSet<CardModel>();
//         public int infiniteAutoPlaysThisTurn;
//         public bool showedCapReachedMessage;
//     }
//     private const int _infiniteAutoPlayCap = 9;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardDrawnEarly(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner.Creature != Owner || !card.Tags.Contains(CardTag.Strike))
//         {
//             return;
//         }
//         Data data = GetInternalData<Data>();
//         bool flag = true;
//         if (Owner.CombatState.HittableEnemies.All((Creature c) => c.HpDisplay.IsInfinite()))
//         {
//             if (data.infiniteAutoPlaysThisTurn >= 9)
//             {
//                 flag = false;
//                 if (!data.showedCapReachedMessage)
//                 {
//                     ThinkCmd.Play(new LocString("powers", "HELLRAISER_POWER.infiniteAutoPlayCapReached"), Owner);
//                     data.showedCapReachedMessage = true;
//                 }
//             }
//             data.infiniteAutoPlaysThisTurn++;
//         }
//         else
//         {
//             ResetInfiniteAutoPlayData();
//         }
//         if (flag)
//         {
//             data.autoPlayingCards.Add(card);
//             await CardCmd.AutoPlay(choiceContext, card, null);
//             data.autoPlayingCards.Remove(card);
//         }
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         ResetInfiniteAutoPlayData();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeAttack(AttackCommand command)
//     {
//         if (!GetInternalData<Data>().autoPlayingCards.Contains(command.ModelSource))
//         {
//             return Task.CompletedTask;
//         }
//         command.WithHitFx("vfx/hellraiser_attack_vfx", command.HitSfx, command.TmpHitSfx).WithAttackerAnim("Cast", command.Attacker.Player.Character.CastAnimDelay).SpawningHitVfxOnEachCreature()
//             .WithHitVfxSpawnedAtBase();
//         return Task.CompletedTask;
//     }
//     private void ResetInfiniteAutoPlayData()
//     {
//         Data internalData = GetInternalData<Data>();
//         internalData.infiniteAutoPlaysThisTurn = 0;
//         internalData.showedCapReachedMessage = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HellraiserPower;

/// `Data.infiniteAutoPlaysThisTurn`
const INFINITE_AUTO_PLAYS: usize = 0;
/// `_infiniteAutoPlayCap`
const INFINITE_AUTO_PLAY_CAP: i32 = 9;
// `Data.showedCapReachedMessage` only gates a `ThinkCmd` speech bubble and `Data.autoPlayingCards`
// is only read by `BeforeAttack` to pick VFX: presentation, dropped.

/// `ResetInfiniteAutoPlayData()`
fn reset_infinite_auto_play_data(g: &mut Game, me: PowerRef) {
    g.power_mut(me).data[INFINITE_AUTO_PLAYS] = 0;
}

hooks! { impl Hooks<PowerRef> for HellraiserPower {
    fn after_card_drawn_early(&self, cx: &mut Cx, me: PowerRef, card: CardUid, _from_hand_draw: bool) -> R {
        if cx.player_creature() != me.owner || !cx.card(card).tags().contains(Tags::STRIKE) {
            return Ok(());
        }
        let mut flag = true;
        // BLOCKED(core): hp-display-is-infinite. C#: `HittableEnemies.All(c => c.HpDisplay.IsInfinite())`
        // (true as well when there are no hittable enemies). The engine has no `Creature.HpDisplay`,
        // so this is evaluated as "no enemy has infinite HP", which is wrong for an empty enemy list
        // and for infinite-HP monsters.
        let all_infinite = false;
        if all_infinite {
            if cx.power(me).data[INFINITE_AUTO_PLAYS] >= INFINITE_AUTO_PLAY_CAP {
                flag = false;
            }
            cx.power_mut(me).data[INFINITE_AUTO_PLAYS] += 1;
        } else {
            reset_infinite_auto_play_data(cx.g, me);
        }
        if flag {
            CardCmd::auto_play(cx, card, None, AutoPlayType::Default, false)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        reset_infinite_auto_play_data(cx.g, me);
        Ok(())
    }

    // DROPPED(BeforeAttack): only swaps hit VFX / attacker animation for auto-played strikes.
}}

impl PowerBehavior for HellraiserPower {
    fn ported(&self) -> bool {
        false
    }
}
