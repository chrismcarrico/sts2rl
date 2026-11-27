// PORT-STATUS: done
//! `IAmInvincible` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/IAmInvincible.cs`
//
// Hooks overridden in C#: AfterAutoPostPlayPhaseEntered
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class IAmInvincible : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(10m, ValueProp.Move));
//     public IAmInvincible()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     public override async Task AfterAutoPostPlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner)
//         {
//             CardPile pile = PileType.Draw.GetPile(Owner);
//             if (pile.Cards.FirstOrDefault() == this)
//             {
//                 await CardPileCmd.AutoPlayFromDrawPile(choiceContext, Owner, 1, CardPilePosition.Top, forceExhaust: false);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IAmInvincible;

hooks! { impl Hooks<CardUid> for IAmInvincible {
    fn after_auto_post_play_phase_entered(&self, cx: &mut Cx, me: CardUid, player: PlayerId) -> R {
        // MP: `if (player == Owner)`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.pc(cx.owner(me)).draw.first() == Some(&me) {
            CardPileCmd::auto_play_from_draw_pile(cx, cx.owner(me), 1, CardPilePosition::Top, false)?;
        }
        Ok(())
    }
}}

impl CardBehavior for IAmInvincible {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        Ok(())
    }
}
