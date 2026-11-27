// PORT-STATUS: done
//! `Shame` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Shame.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Shame : CardModel
// {
//     private const string _frailKey = "Frail";
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<FrailPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Frail", 1m));
//     public override bool HasTurnEndInHandEffect => true;
//     public Shame()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         bool alreadyHasFrail = Owner.Creature.HasPower<FrailPower>();
//         PowerModel powerModel = await PowerCmd.Apply<FrailPower>(choiceContext, Owner.Creature, DynamicVars["Frail"].BaseValue, null, this);
//         if (powerModel != null && !alreadyHasFrail)
//         {
//             powerModel.SkipNextDurationTick = true;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Shame;

impl Hooks<CardUid> for Shame {}

impl CardBehavior for Shame {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        let p = cx.owner_creature(me);
        let already_has_frail = cx.has_power(p, PowerId::FrailPower);
        let amount = cx.card(me).var(Var::Frail);
        let power_model = PowerCmd::apply(cx, PowerId::FrailPower, p, amount, None, Some(me))?;
        if let Some(pm) = power_model {
            if !already_has_frail {
                cx.power_mut(pm).skip_next_duration_tick = true;
            }
        }
        Ok(())
    }
}
