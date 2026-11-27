// PORT-STATUS: done
//! `DefendNecrobinder` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DefendNecrobinder.cs`
//
// Other overrides: GainsBlock, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DefendNecrobinder : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Defend };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(5m, ValueProp.Move));
//     public DefendNecrobinder()
//         : base(1, CardType.Skill, CardRarity.Basic, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DefendNecrobinder;

impl Hooks<CardUid> for DefendNecrobinder {}

impl CardBehavior for DefendNecrobinder {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        Ok(())
    }
}
