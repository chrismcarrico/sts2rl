// PORT-STATUS: done
//! `UltimateDefend` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/UltimateDefend.cs`
//
// Other overrides: GainsBlock, CanonicalTags, OnUpgrade, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class UltimateDefend : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Defend };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(11m, ValueProp.Move));
//     public UltimateDefend()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(4m);
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UltimateDefend;

impl Hooks<CardUid> for UltimateDefend {}

impl CardBehavior for UltimateDefend {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        Ok(())
    }
}
