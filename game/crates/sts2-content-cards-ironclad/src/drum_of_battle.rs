// PORT-STATUS: done
//! `DrumOfBattle` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DrumOfBattle.cs`
//
// Hooks overridden in C#: AfterCardExhausted
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DrumOfBattle : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new EnergyVar(2)
//     });
//     public DrumOfBattle()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card == this && CombatState != null)
//         {
//             int playCount = await GeneratePlayCount(CombatState, null);
//             for (int i = 0; i < playCount; i++)
//             {
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DrumOfBattle;

hooks! { impl Hooks<CardUid> for DrumOfBattle {
    fn after_card_exhausted(&self, cx: &mut Cx, me: CardUid, card: CardUid, _caused_by_ethereal: bool) -> R {
        if card == me && cx.in_combat() {
            // `GeneratePlayCount(CombatState, null)`
            let (play_count, mods) = hook::modify_card_play_count(cx.g, me, card::enchanted_replay_count(cx.g, me) + 1, None);
            hook::after_modifying_card_play_count(cx, me, &mods)?;
            for _ in 0..play_count {
                PlayerCmd::gain_energy(cx, cx.owner(me), cx.card(me).var(Var::Energy))?;
            }
        }
        Ok(())
    }
}}

impl CardBehavior for DrumOfBattle {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
