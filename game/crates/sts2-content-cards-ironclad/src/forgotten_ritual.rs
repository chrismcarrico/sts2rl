// PORT-STATUS: done
//! `ForgottenRitual` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ForgottenRitual.cs`
//
// Other overrides: ShouldGlowGoldInternal, CanonicalKeywords, ExtraRunAssetPaths, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ForgottenRitual : CardModel
// {
//     protected override bool ShouldGlowGoldInternal => WasCardExhaustedThisTurn;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         EnergyHoverTip,
//         HoverTipFactory.FromKeyword(CardKeyword.Exhaust)
//     });
//     protected override IEnumerable<string> ExtraRunAssetPaths => NGroundFireVfx.AssetPaths;
//     private bool WasCardExhaustedThisTurn => CombatManager.Instance.History.Entries.OfType<CardExhaustedEntry>().Any((CardExhaustedEntry e) => e.HappenedThisTurn(CombatState) && e.Card.Owner == Owner);
//     public ForgottenRitual()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (WasCardExhaustedThisTurn)
//         {
//             NGroundFireVfx child = NGroundFireVfx.Create(Owner.Creature, VfxColor.Purple);
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//             await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ForgottenRitual;

/// `WasCardExhaustedThisTurn`
fn was_card_exhausted_this_turn(g: &Game, me: CardUid) -> bool {
    // MP: `e.Card.Owner == Owner`: only this card's owner's exhausts count.
    let owner = g.owner(me);
    g.history().iter().any(|e| matches!(e.kind, HistoryKind::CardExhausted { card } if g.card(card).owner == owner) && e.happened_this_turn(g))
}

impl Hooks<CardUid> for ForgottenRitual {}

impl CardBehavior for ForgottenRitual {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        if was_card_exhausted_this_turn(cx.g, me) {
            let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
            PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        }
        Ok(())
    }
}
