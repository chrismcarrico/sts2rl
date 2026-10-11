// PORT-STATUS: stub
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

impl Hooks<CreatureId> for Noisebot {}

impl MonsterBehavior for Noisebot {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
