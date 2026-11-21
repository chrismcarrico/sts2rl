// PORT-STATUS: done
//! `EntropyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EntropyPower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class EntropyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Transform));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, Amount);
//         List<CardModel> list = (await CardSelectCmd.FromHand(choiceContext, player, prefs, null, this)).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformToRandom(item, player.RunState.Rng.CombatCardSelection);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EntropyPower;

hooks! { impl Hooks<PowerRef> for EntropyPower {
    fn after_player_turn_start(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Player) return;`
        if cx.player_of(me.owner) != Some(player) {
            return Ok(());
        }
        let prefs = Prefs::transform(cx.power(me).amount);
        let list = CardSelectCmd::from_hand(cx, player, prefs, None, ModelRef::Power(me))?;
        for item in list {
            // `CardCmd.TransformToRandom(item, rng)`: `Transform` returns before resolving the
            // replacement when the combat is ending; otherwise `CardTransformation(original)
            // .GetReplacement(rng)` is `CardFactory.CreateRandomCardForTransform(original, isInCombat, rng)`.
            if hook::is_ending(cx.g) {
                continue;
            }
            let replacement = run::with_rng(cx.g, RngSel::Run(Stream::CombatCardSelection), |g, r| {
                CardFactory::create_random_card_for_transform(g, item, true, r)
            });
            CardCmd::transform(cx, item, replacement)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for EntropyPower {}
