// PORT-STATUS: done
//! `Mimic` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Mimic.cs`
//
// Other overrides: MultiplayerConstraint, CanonicalKeywords, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Mimic : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedBlockVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? target) => target?.Block ?? 0)
//     });
//     public override bool GainsBlock => true;
//     public Mimic()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.CalculatedBlock.Calculate(cardPlay.Target), DynamicVars.CalculatedBlock.Props, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Mimic;

impl Hooks<CardUid> for Mimic {}

// Multiplayer only (`MultiplayerConstraint`): cannot appear in single player; ported literally.
impl CardBehavior for Mimic {
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, target: Option<CreatureId>) -> Dec {
        Dec::from_i32(target.map_or(0, |t| g.creature(t).block))
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let amount = vars::calculate(cx.g, me, Var::CalculatedBlock, Some(target));
        let props = cx.card(me).var_def(Var::CalculatedBlock).props;
        let p = cx.owner_creature(me);
        CreatureCmd::gain_block(cx, p, amount, props, Some(play))?;
        Ok(())
    }
}
