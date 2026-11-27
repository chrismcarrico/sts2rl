// PORT-STATUS: done
//! `Offering` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Offering.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Offering : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new HpLossVar(6m),
//         new EnergyVar(2),
//         new CardsVar(3)
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public Offering()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Offering;

impl Hooks<CardUid> for Offering {}

impl CardBehavior for Offering {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let hp_loss = cx.card(me).var(Var::HpLoss);
        CreatureCmd::damage_one(cx, cx.owner_creature(me), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE, Some(cx.owner_creature(me)), Some(me))?;
        let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
        PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
