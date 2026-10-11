// PORT-STATUS: stub
//! `Glitterstream` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Glitterstream.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Glitterstream : CardModel
// {
//     private const string _blockNextTurnKey = "BlockNextTurn";
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(11m, ValueProp.Move),
//         new BlockVar("BlockNextTurn", 5m, ValueProp.Move)
//     });
//     public Glitterstream()
//         : base(2, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         BlockVar blockVar = (BlockVar)DynamicVars["BlockNextTurn"];
//         decimal blockNextTurnAmount = Hook.ModifyBlock(CombatState, Owner.Creature, blockVar.BaseValue, blockVar.Props, this, cardPlay, out IEnumerable<AbstractModel> _);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<BlockNextTurnPower>(choiceContext, Owner.Creature, blockNextTurnAmount, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(2m);
//         DynamicVars["BlockNextTurn"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Glitterstream;

impl Hooks<CardUid> for Glitterstream {}

impl CardBehavior for Glitterstream {
    fn ported(&self) -> bool {
        false
    }
}
