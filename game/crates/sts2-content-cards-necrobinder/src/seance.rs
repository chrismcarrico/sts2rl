// PORT-STATUS: done
//! `Seance` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Seance.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Seance : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Ethereal);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Soul>());
//     public Seance()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         List<CardModel> selection = (await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner), Owner, new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, DynamicVars.Cards.IntValue))).ToList();
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (CardModel item in selection)
//         {
//             await CardCmd.TransformTo<Soul>(item);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Seance;

impl Hooks<CardUid> for Seance {}

impl CardBehavior for Seance {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let selection = CardSelectCmd::from_combat_pile(cx, cx.owner(me), PileType::Draw, Prefs::transform(cx.card(me).var_int(Var::Cards)), None)?;
        for item in selection {
            // `CardCmd.TransformTo<Soul>(item)`: `original.CardScope.CreateCard<Soul>(owner)` then `Transform`.
            let replacement = combat::create_card(cx.g, cx.owner(me), CardId::Soul);
            CardCmd::transform(cx, item, replacement)?;
        }
        Ok(())
    }
}
