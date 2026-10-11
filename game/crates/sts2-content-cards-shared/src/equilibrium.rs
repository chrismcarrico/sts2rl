// PORT-STATUS: done
//! `Equilibrium` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Equilibrium.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Equilibrium : CardModel
// {
//     private const string _equilibriumKey = "Equilibrium";
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(13m, ValueProp.Move),
//         new DynamicVar("Equilibrium", 1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//     public Equilibrium()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<RetainHandPower>(choiceContext, Owner.Creature, DynamicVars["Equilibrium"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Equilibrium;

impl Hooks<CardUid> for Equilibrium {}

impl CardBehavior for Equilibrium {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let p = cx.player_creature();
        CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        let amount = cx.card(me).var(Var::Equilibrium);
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::RetainHandPower, amount)?;
        Ok(())
    }
}
