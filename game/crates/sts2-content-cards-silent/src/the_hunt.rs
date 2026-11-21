// PORT-STATUS: done
//! `TheHunt` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheHunt.cs`
//
// Other overrides: CanBeGeneratedInCombat, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheHunt : CardModel
// {
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Fatal));
//     public TheHunt()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         AbstractRoom currentRoom = CombatState.RunState.CurrentRoom;
//         if (currentRoom is CombatRoom combatRoom)
//         {
//             ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//             bool shouldTriggerFatal = cardPlay.Target.Powers.All((PowerModel p) => p.ShouldOwnerDeathTriggerFatal());
//             AttackCommand attackCommand = await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_slash")
//                 .Execute(choiceContext);
//             if (shouldTriggerFatal && attackCommand.Results.SelectMany((List<DamageResult> r) => r).Any((DamageResult r) => r.WasTargetKilled))
//             {
//                 combatRoom.AddExtraReward(Owner, new CardReward(CardCreationOptions.ForRoom(Owner, combatRoom.RoomType), 3, Owner));
//                 await PowerCmd.Apply<TheHuntPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::run::types::{AfterCombat, CardCreationOptions, Reward};

pub struct TheHunt;

impl Hooks<CardUid> for TheHunt {}

impl CardBehavior for TheHunt {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // `CombatState.RunState.CurrentRoom is CombatRoom`: always true while a card is being played.
        let target = play.target.expect("cardPlay.Target");
        let should_trigger_fatal = cx.powers_of(target).all(|p| power_b(cx.power(p).id).should_owner_death_trigger_fatal(cx.g, p));
        let attack_command = DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        if should_trigger_fatal && attack_command.all_results().any(|r| r.was_target_killed) {
            // combatRoom.AddExtraReward(Owner, new CardReward(CardCreationOptions.ForRoom(Owner, combatRoom.RoomType), 3, Owner))
            // A sandbox combat has no room to hold rewards.
            if cx.in_run() {
                let room_type = cx.combat().room_type;
                let reward = Reward::cards(CardCreationOptions::for_room(cx.g, cx.owner(me), room_type), 3);
                // An event-started combat keeps its room's extra rewards with the pending `AfterCombat::Event`.
                match &mut cx.run_mut().after_combat {
                    Some(AfterCombat::Event { extra_rewards, .. }) => extra_rewards.push(reward),
                    _ => cx.run_mut().extra_rewards.push(reward),
                }
            }
            let p = cx.owner_creature(me);
            PowerCmd::apply(cx, PowerId::TheHuntPower, p, Dec::from_i32(1), Some(p), Some(me))?;
        }

        Ok(())
    }
}
