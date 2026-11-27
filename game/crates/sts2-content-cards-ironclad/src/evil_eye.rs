// PORT-STATUS: done
//! `EvilEye` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EvilEye.cs`
//
// Other overrides: GainsBlock, ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EvilEye : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override bool ShouldGlowGoldInternal => WasCardExhaustedThisTurn;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(8m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     private bool WasCardExhaustedThisTurn => CombatManager.Instance.History.Entries.OfType<CardExhaustedEntry>().Any((CardExhaustedEntry e) => e.HappenedThisTurn(CombatState) && e.Card.Owner == Owner);
//     public EvilEye()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         VfxCmd.PlayOnCreatureCenter(Owner.Creature, "vfx/vfx_gaze");
//         int blockGains = ((!WasCardExhaustedThisTurn) ? 1 : 2);
//         for (int i = 0; i < blockGains; i++)
//         {
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EvilEye;

/// `WasCardExhaustedThisTurn`
fn was_card_exhausted_this_turn(g: &Game, me: CardUid) -> bool {
    // MP: `e.Card.Owner == Owner`: only this card's owner's exhausts count.
    let owner = g.owner(me);
    g.history().iter().any(|e| matches!(e.kind, HistoryKind::CardExhausted { card } if g.card(card).owner == owner) && e.happened_this_turn(g))
}

impl Hooks<CardUid> for EvilEye {}

impl CardBehavior for EvilEye {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let block_gains = if !was_card_exhausted_this_turn(cx.g, me) { 1 } else { 2 };
        for _ in 0..block_gains {
            CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        }
        Ok(())
    }
}
