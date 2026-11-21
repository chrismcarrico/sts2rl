// PORT-STATUS: done
//! `Noisebot` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Noisebot.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Noisebot : MonsterModel
// {
//     private const int _noiseStatusCount = 2;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 18);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 24, 23);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override Task AfterAddedToRoom()
//     {
//         base.AfterAddedToRoom();
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Creature);
//             FabricatorNormal.SetBotFallPosition(creatureNode);
//         }
//         return Task.CompletedTask;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("NOISE_MOVE", NoiseMove, new StatusIntent(2));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task NoiseMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         foreach (Creature target in targets)
//         {
//             Player player = target.Player ?? target.PetOwner;
//             CardPileAddResult[] statusCards = new CardPileAddResult[2];
//             CardModel card = CombatState.CreateCard<Dazed>(player);
//             CardPileAddResult[] array = statusCards;
//             array[0] = await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, null);
//             CardModel card2 = CombatState.CreateCard<Dazed>(player);
//             array = statusCards;
//             array[1] = await CardPileCmd.AddGeneratedCardToCombat(card2, PileType.Draw, null, CardPilePosition.Random);
//             if (LocalContext.IsMe(player))
//             {
//                 CardCmd.PreviewCardPileAdd(statusCards);
//                 await Cmd.Wait(1f);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Noisebot;

const NOISE_STATUS_COUNT: i32 = 2;

impl Hooks<CreatureId> for Noisebot {}

impl MonsterBehavior for Noisebot {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let noise = b.mv("NOISE_MOVE", noise_move, vec![Intent::Status(NOISE_STATUS_COUNT.into())]);
            b.follow(noise, noise);
            b.initial(noise);
        })
    }
    // DROPPED: AfterAddedToRoom: only positions the creature node (FabricatorNormal.SetBotFallPosition).
}

fn noise_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    for &target in targets {
        // MP: `Player player = target.Player ?? target.PetOwner`
        let player = cx.controller_of(target).expect("a move target is a player or a pet");
        let card = combat::create_card(cx.g, player, CardId::Dazed);
        CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Discard, false, CardPilePosition::Bottom)?;
        let card2 = combat::create_card(cx.g, player, CardId::Dazed);
        CardPileCmd::add_generated_card_to_combat(cx, card2, PileType::Draw, false, CardPilePosition::Random)?;
        // MP-OK: `if (LocalContext.IsMe(player)) PreviewCardPileAdd(...)`: preview only.
    }
    Ok(())
}
