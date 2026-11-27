// PORT-STATUS: done
//! `Prolong` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Prolong.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Prolong : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Prolong()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         Creature creature = Owner.Creature;
//         await PowerCmd.Apply<BlockNextTurnPower>(choiceContext, creature, creature.Block, creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Prolong;

impl Hooks<CardUid> for Prolong {}

impl CardBehavior for Prolong {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let creature = cx.owner_creature(me);
        let block = Dec::from_i32(cx.creature(creature).block);
        PowerCmd::apply(cx, PowerId::BlockNextTurnPower, creature, block, Some(creature), Some(me))?;
        Ok(())
    }
}
