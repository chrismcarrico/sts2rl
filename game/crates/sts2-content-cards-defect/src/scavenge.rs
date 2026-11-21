// PORT-STATUS: done
//! `Scavenge` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Scavenge.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Scavenge : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         EnergyHoverTip,
//         HoverTipFactory.FromKeyword(CardKeyword.Exhaust)
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     public Scavenge()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel cardModel = (await CardSelectCmd.FromHand(choiceContext, Owner, new CardSelectorPrefs(CardSelectorPrefs.ExhaustSelectionPrompt, 1), null, this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.Exhaust(choiceContext, cardModel);
//         }
//         await PowerCmd.Apply<EnergyNextTurnPower>(choiceContext, Owner.Creature, DynamicVars.Energy.IntValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Scavenge;

impl Hooks<CardUid> for Scavenge {}

impl CardBehavior for Scavenge {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::exhaust(1), None, ModelRef::Card(me))?;
        if let Some(&card_model) = sel.first() {
            CardCmd::exhaust(cx, card_model, false)?;
        }
        let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
        PowerCmd::apply(cx, PowerId::EnergyNextTurnPower, owner, energy, Some(owner), Some(me))?;
        Ok(())
    }
}
