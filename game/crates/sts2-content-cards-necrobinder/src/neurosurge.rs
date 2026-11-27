// PORT-STATUS: done
//! `Neurosurge` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Neurosurge.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Neurosurge : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new PowerVar<NeurosurgePower>(3m),
//         new EnergyVar(3),
//         new CardsVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<DoomPower>(),
//         EnergyHoverTip
//     });
//     public Neurosurge()
//         : base(0, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         await PowerCmd.Apply<NeurosurgePower>(choiceContext, Owner.Creature, DynamicVars["NeurosurgePower"].IntValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Neurosurge;

impl Hooks<CardUid> for Neurosurge {}

impl CardBehavior for Neurosurge {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PlayerCmd::gain_energy(cx, cx.owner(me), cx.card(me).var(Var::Energy))?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        let amount = Dec::from_i32(cx.card(me).var_int(Var::NeurosurgePower));
        PowerCmd::apply(cx, PowerId::NeurosurgePower, cx.owner_creature(me), amount, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
