// PORT-STATUS: done
//! `BigBang` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BigBang.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BigBang : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new CardsVar(1),
//         new EnergyVar(1),
//         new StarsVar(1),
//         new ForgeVar(5)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(EnergyHoverTip);
//             list.AddRange(HoverTipFactory.FromForge());
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public BigBang()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::forge_var;

pub struct BigBang;

impl Hooks<CardUid> for BigBang {}

impl CardBehavior for BigBang {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        PlayerCmd::gain_stars(cx, cx.owner(me), cx.card(me).var(Var::Stars))?;
        PlayerCmd::gain_energy(cx, cx.owner(me), Dec::from_i32(cx.card(me).var_int(Var::Energy)))?;
        forge_var(cx, me)
    }
}
