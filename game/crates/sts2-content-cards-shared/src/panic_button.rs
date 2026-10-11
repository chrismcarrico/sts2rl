// PORT-STATUS: done
//! `PanicButton` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PanicButton.cs`
//
// Other overrides: GainsBlock, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PanicButton : CardModel
// {
//     private const string _turnsKey = "Turns";
//     public override bool GainsBlock => true;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(30m, ValueProp.Move),
//         new DynamicVar("Turns", 2m)
//     });
//     public PanicButton()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<NoBlockPower>(choiceContext, Owner.Creature, DynamicVars["Turns"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(10m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PanicButton;

impl Hooks<CardUid> for PanicButton {}

impl CardBehavior for PanicButton {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let p = cx.player_creature();
        CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        let amount = cx.card(me).var(Var::Turns);
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::NoBlockPower, amount)?;
        Ok(())
    }
}
