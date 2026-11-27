// PORT-STATUS: done
//! `ExpectAFight` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ExpectAFight.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ExpectAFight : CardModel
// {
//     private const string _calculatedEnergyKey = "CalculatedEnergy";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new EnergyVar(0),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedEnergy").WithMultiplier((CardModel card, Creature? _) => PileType.Hand.GetPile(card.Owner).Cards.Count((CardModel c) => c.Type == CardType.Attack))
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public ExpectAFight()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PlayerCmd.GainEnergy(((CalculatedVar)DynamicVars["CalculatedEnergy"]).Calculate(cardPlay.Target), Owner);
//         await PowerCmd.Apply<NoEnergyGainPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ExpectAFight;

impl Hooks<CardUid> for ExpectAFight {}

impl CardBehavior for ExpectAFight {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let energy = vars::calculate(cx.g, me, Var::CalculatedEnergy, play.target);
        PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        PowerCmd::apply(cx, PowerId::NoEnergyGainPower, cx.owner_creature(me), Dec::ONE, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        Dec::from_i32(g.pc(g.owner(_me)).hand.iter().filter(|c| g.card(**c).ty() == CardType::Attack).count() as i32)
    }
}
