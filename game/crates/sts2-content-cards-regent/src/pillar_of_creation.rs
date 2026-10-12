// PORT-STATUS: done
//! `PillarOfCreation` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PillarOfCreation.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PillarOfCreation : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(3m, ValueProp.Unpowered));
//     public PillarOfCreation()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<PillarOfCreationPower>(choiceContext, Owner.Creature, DynamicVars.Block.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

pub struct PillarOfCreation;

impl Hooks<CardUid> for PillarOfCreation {}

impl CardBehavior for PillarOfCreation {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::PillarOfCreationPower, cx.card(me).var(Var::Block))?;
        Ok(())
    }
}
