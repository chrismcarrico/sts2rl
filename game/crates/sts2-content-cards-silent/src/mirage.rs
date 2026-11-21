// PORT-STATUS: done
//! `Mirage` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Mirage.cs`
//
// Other overrides: GainsBlock, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Mirage : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedBlockVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => card.CombatState?.Enemies.Where((Creature c) => c.IsAlive).Sum((Creature c) => c.GetPowerAmount<PoisonPower>()) ?? 0)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Mirage()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.CalculatedBlock.Calculate(cardPlay.Target), DynamicVars.CalculatedBlock.Props, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Mirage;

impl Hooks<CardUid> for Mirage {}

impl CardBehavior for Mirage {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let amount = vars::calculate(cx.g, me, Var::CalculatedBlock, play.target);
        let props = cx.card(me).var_def(Var::CalculatedBlock).props;
        CreatureCmd::gain_block(cx, cx.owner_creature(me), amount, props, Some(play))?;

        Ok(())
    }

    /// Total Poison on living enemies.
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        let n: i32 = g.enemies().into_iter().filter(|c| g.is_alive(*c)).map(|c| g.power_amount(c, PowerId::PoisonPower)).sum();
        Dec::from_i32(n)
    }

}
