// PORT-STATUS: done
//! `Rally` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rally.cs`
//
// Other overrides: MultiplayerConstraint, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rally : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(12m, ValueProp.Move));
//     public Rally()
//         : base(2, CardType.Skill, CardRarity.Rare, TargetType.AllAllies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<Creature> enumerable = from c in CombatState.GetTeammatesOf(Owner.Creature)
//             where c != null && c.IsAlive && c.IsPlayer
//             select c;
//         foreach (Creature item in enumerable)
//         {
//             await CreatureCmd.GainBlock(item, DynamicVars.Block, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rally;

impl Hooks<CardUid> for Rally {}

// Multiplayer only (`MultiplayerConstraint`): every living player gains Block.
impl CardBehavior for Rally {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        // MP: `GetTeammatesOf(Owner.Creature).Where(c => c.IsAlive && c.IsPlayer)` (the owner included)
        let enumerable: Vec<CreatureId> = cx.teammates_of(p).into_iter().filter(|&c| cx.is_alive(c) && cx.creature(c).is_player).collect();
        for item in enumerable {
            CreatureCmd::gain_block_var(cx, item, me, Var::Block, Some(play))?;
        }
        Ok(())
    }
}
