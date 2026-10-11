// PORT-STATUS: done
//! `TheGambit` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheGambit.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheGambit : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(50m, ValueProp.Move));
//     public TheGambit()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<TheGambitPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(25m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheGambit;

impl Hooks<CardUid> for TheGambit {}

impl CardBehavior for TheGambit {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let p = cx.player_creature();
        CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::TheGambitPower, Dec::ONE)?;
        Ok(())
    }
}
