// PORT-STATUS: done
//! `Relax` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Relax.cs`
//
// Other overrides: GainsBlock, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Relax : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new BlockVar(15m, ValueProp.Move),
//         new CardsVar(2),
//         new EnergyVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Relax()
//         : base(3, CardType.Skill, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<DrawCardsNextTurnPower>(choiceContext, Owner.Creature, DynamicVars.Cards.BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<EnergyNextTurnPower>(choiceContext, Owner.Creature, DynamicVars.Energy.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(2m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Relax;

impl Hooks<CardUid> for Relax {}

impl CardBehavior for Relax {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let p = cx.player_creature();
        CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        let (cards, energy) = (cx.card(me).var(Var::Cards), cx.card(me).var(Var::Energy));
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::DrawCardsNextTurnPower, cards)?;
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::EnergyNextTurnPower, energy)?;
        Ok(())
    }
}
