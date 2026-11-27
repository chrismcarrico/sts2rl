// PORT-STATUS: done
//! `ThrummingHatchet` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ThrummingHatchet.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ThrummingHatchet : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(11m, ValueProp.Move));
//     public ThrummingHatchet()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && CombatManager.Instance.History.CardPlaysFinished.Any((CardPlayFinishedEntry e) => e.HappenedLastPlayerTurn(Owner) && e.CardPlay.Card == this))
//         {
//             CardPile? pile = Pile;
//             if (pile == null || pile.Type != PileType.Hand)
//             {
//                 await CardPileCmd.Add(this, PileType.Hand);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThrummingHatchet;

hooks! { impl Hooks<CardUid> for ThrummingHatchet {
    fn before_hand_draw(&self, cx: &mut Cx, me: CardUid, player: PlayerId) -> R {
        // MP: `player == Owner && ...`
        if player != cx.owner(me) {
            return Ok(());
        }
        let played_last_turn = {
            let g: &Game = cx.g;
            g.card_plays_finished().any(|(e, p)| e.happened_last_player_turn(g) && p.card == me)
        };
        if played_last_turn && cx.card(me).pile != PileType::Hand {
            CardPileCmd::add_to(cx, me, PileType::Hand)?;
        }
        Ok(())
    }
}}

impl CardBehavior for ThrummingHatchet {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        Ok(())
    }
}
