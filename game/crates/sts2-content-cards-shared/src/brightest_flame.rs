// PORT-STATUS: done
//! `BrightestFlame` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BrightestFlame.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BrightestFlame : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new MaxHpVar(1m),
//         new EnergyVar(2),
//         new CardsVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public BrightestFlame()
//         : base(0, CardType.Skill, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         await CreatureCmd.LoseMaxHp(choiceContext, Owner.Creature, DynamicVars.MaxHp.BaseValue, isFromCard: true);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BrightestFlame;

impl Hooks<CardUid> for BrightestFlame {}

impl CardBehavior for BrightestFlame {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let (energy, cards, max_hp) = {
            let c = cx.card(me);
            (c.var_int(Var::Energy), c.var(Var::Cards), c.var(Var::MaxHp))
        };
        PlayerCmd::gain_energy(cx, cx.owner(me), Dec::from_i32(energy))?;
        CardPileCmd::draw(cx, cx.owner(me), cards, false)?;
        let p = cx.owner_creature(me);
        CreatureCmd::lose_max_hp(cx, p, max_hp, true)
    }
}
