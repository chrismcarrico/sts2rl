// PORT-STATUS: done
//! `Sacrifice` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Sacrifice.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalKeywords, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Sacrifice : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Retain);
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedBlockVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => card.Owner.IsOstyAlive ? (card.Owner.Osty.MaxHp * 2) : 0)
//     });
//     public Sacrifice()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             decimal blockGain = DynamicVars.CalculatedBlock.Calculate(cardPlay.Target);
//             await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//             await CreatureCmd.Kill(Owner.Osty);
//             await CreatureCmd.GainBlock(Owner.Creature, blockGain, DynamicVars.CalculatedBlock.Props, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Sacrifice;

impl Hooks<CardUid> for Sacrifice {}

impl CardBehavior for Sacrifice {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        if cx.is_osty_alive_of(cx.owner(me)) {
            let block_gain = vars::calculate(cx.g, me, Var::CalculatedBlock, play.target);
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            CreatureCmd::kill(cx, osty, false)?;
            let props = cx.card(me).var_def(Var::CalculatedBlock).props;
            CreatureCmd::gain_block(cx, cx.owner_creature(me), block_gain, props, Some(play))?;
        }
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        if g.is_osty_alive_of(g.owner(_me)) {
            Dec::from_i32(g.creature(g.osty_of(g.owner(_me)).expect("Owner.Osty")).max_hp * 2)
        } else {
            Dec::ZERO
        }
    }
}
