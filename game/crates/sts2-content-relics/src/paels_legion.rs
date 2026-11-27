// PORT-STATUS: done
//! `PaelsLegion` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsLegion.cs`
//
// Hooks overridden in C#: BeforeCombatStart, ModifyBlockMultiplicative, AfterModifyingBlockAmount, AfterCardPlayed, AfterSideTurnStart, AfterCombatEnd
// Other overrides: AddsPet, Rarity, ShowCounter, DisplayAmount, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsLegion : RelicModel
// {
//     private const string _turnsKey = "Turns";
//     private string _skin = SkinOptions[0];
//     private int _cooldown;
//     private bool _triggeredBlockLastTurn;
//     private CardPlay? _affectedCardPlay;
//     public override bool AddsPet => true;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override bool ShowCounter => DisplayAmount > 0;
//     public static string[] SkinOptions => new string[4] { "eyes", "horns", "spikes", "wings" };
//     [SavedProperty]
//     public string Skin
//     {
//         get
//         {
//             return _skin;
//         }
//         set
//         {
//             AssertMutable();
//             _skin = value;
//         }
//     }
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!CombatManager.Instance.IsInProgress)
//             {
//                 return -1;
//             }
//             if (IsCanonical)
//             {
//                 return -1;
//             }
//             if (_cooldown <= 0)
//             {
//                 return -1;
//             }
//             return _cooldown;
//         }
//     }
//     private int Cooldown
//     {
//         get
//         {
//             return _cooldown;
//         }
//         set
//         {
//             AssertMutable();
//             _cooldown = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     private bool TriggeredBlockLastTurn
//     {
//         get
//         {
//             return _triggeredBlockLastTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _triggeredBlockLastTurn = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     private CardPlay? AffectedCardPlay
//     {
//         get
//         {
//             return _affectedCardPlay;
//         }
//         set
//         {
//             AssertMutable();
//             _affectedCardPlay = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Turns", 2m));
//     public override async Task AfterObtained()
//     {
//         Skin = new Rng(Owner, Id).NextItem(SkinOptions);
//         if (CombatManager.Instance.IsInProgress)
//         {
//             await SummonPet();
//         }
//     }
//     public override async Task BeforeCombatStart()
//     {
//         await SummonPet();
//     }
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (!props.IsCardOrMonsterMove())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner != Owner)
//         {
//             return 1m;
//         }
//         if (Cooldown > 0)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override Task AfterModifyingBlockAmount(decimal modifiedAmount, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (modifiedAmount <= 0m)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (AffectedCardPlay != null && AffectedCardPlay != cardPlay)
//         {
//             return Task.CompletedTask;
//         }
//         AffectedCardPlay = cardPlay;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (AffectedCardPlay != null && AffectedCardPlay == cardPlay)
//         {
//             Flash();
//             AffectedCardPlay = null;
//             Cooldown = DynamicVars["Turns"].IntValue;
//             Status = RelicStatus.Normal;
//             MegaCrit.Sts2.Core.Models.Monsters.PaelsLegion paelsLegion = (MegaCrit.Sts2.Core.Models.Monsters.PaelsLegion)Owner.PlayerCombatState.GetPet<MegaCrit.Sts2.Core.Models.Monsters.PaelsLegion>().Monster;
//             await CreatureCmd.TriggerAnim(paelsLegion.Creature, "BlockTrigger", 0.15f);
//             TriggeredBlockLastTurn = true;
//         }
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             bool flag = Cooldown > 0;
//             Cooldown--;
//             if (Cooldown <= 0)
//             {
//                 Status = RelicStatus.Active;
//                 InvokeDisplayAmountChanged();
//             }
//             MegaCrit.Sts2.Core.Models.Monsters.PaelsLegion paelsLegion = (MegaCrit.Sts2.Core.Models.Monsters.PaelsLegion)Owner.PlayerCombatState.GetPet<MegaCrit.Sts2.Core.Models.Monsters.PaelsLegion>().Monster;
//             if (Cooldown > 0 && TriggeredBlockLastTurn)
//             {
//                 await CreatureCmd.TriggerAnim(paelsLegion.Creature, "SleepTrigger", 0.15f);
//             }
//             else if ((Cooldown <= 0) & flag)
//             {
//                 await CreatureCmd.TriggerAnim(paelsLegion.Creature, "WakeUpTrigger", 0.15f);
//             }
//             TriggeredBlockLastTurn = false;
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         Cooldown = 0;
//         TriggeredBlockLastTurn = false;
//         AffectedCardPlay = null;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     private async Task SummonPet()
//     {
//         await PlayerCmd.AddPet<MegaCrit.Sts2.Core.Models.Monsters.PaelsLegion>(Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsLegion;

/// `_cooldown`
const COOLDOWN: usize = 0;
/// `_affectedCardPlay`: the play's serial + 1 (0 = null).
const AFFECTED_CARD_PLAY: usize = 1;

// DROPPED: `Skin` (cosmetic; rolled from a private `new Rng(Owner, Id)`, no shared stream is touched),
// `_triggeredBlockLastTurn` (only selects the pet's sleep/wake animation), `Status`.

fn play_key(play: &CardPlay) -> i32 {
    play.serial as i32 + 1
}

/// `SummonPet()`
fn summon_pet(cx: &mut Cx, me: RelicRef) -> R {
    // MP: `PlayerCmd.AddPet<PaelsLegion>(Owner)`
    OstyCmd::add_pet(cx, cx.owner(me), MonsterId::PaelsLegion)?;
    Ok(())
}

hooks! { impl Hooks<RelicRef> for PaelsLegion {
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        summon_pet(cx, _me)
    }
    fn modify_block_multiplicative(&self, g: &Game, me: RelicRef, _target: CreatureId, _block: Dec, props: ValueProp, card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        if !props.is_card_or_monster_move() {
            return Dec::ONE;
        }
        let Some(card_source) = card_source else { return Dec::ONE };
        // MP: `if (cardSource.Owner != Owner) return 1m;`
        if g.card(card_source).owner != g.owner(me) {
            return Dec::ONE;
        }
        if g.relic(me).unwrap().state[COOLDOWN] > 0 {
            return Dec::ONE;
        }
        Dec::from_i32(2)
    }
    fn after_modifying_block_amount(&self, cx: &mut Cx, me: RelicRef, modified_amount: Dec, _card_source: Option<CardUid>, play: Option<&CardPlay>) -> R {
        if modified_amount <= Dec::ZERO {
            return Ok(());
        }
        let Some(play) = play else { return Ok(()) };
        let affected = cx.relic(me).unwrap().state[AFFECTED_CARD_PLAY];
        if affected != 0 && affected != play_key(play) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[AFFECTED_CARD_PLAY] = play_key(play);
        Ok(())
    }
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        let affected = cx.relic(me).unwrap().state[AFFECTED_CARD_PLAY];
        if affected != 0 && affected == play_key(play) {
            let turns = cx.relic_var(RelicId::PaelsLegion, Var::Turns).trunc_i32();
            let st = &mut cx.relic_mut(me).unwrap().state;
            st[AFFECTED_CARD_PLAY] = 0;
            st[COOLDOWN] = turns;
        }
        Ok(())
    }
    fn after_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(me)) {
            // As in C#, the cooldown keeps counting down below zero.
            cx.relic_mut(me).unwrap().state[COOLDOWN] -= 1;
        }
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        let st = &mut cx.relic_mut(me).unwrap().state;
        st[COOLDOWN] = 0;
        st[AFFECTED_CARD_PLAY] = 0;
        Ok(())
    }
}}

impl RelicBehavior for PaelsLegion {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        if hook::in_progress(cx.g) {
            summon_pet(cx, _me)?;
        }
        Ok(())
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        let cooldown = g.relic(me).unwrap().state[COOLDOWN];
        if !hook::in_progress(g) || cooldown <= 0 {
            return None;
        }
        Some(cooldown)
    }
}
