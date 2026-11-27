// PORT-STATUS: done
//! `Soul` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Soul.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Soul : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public Soul()
//         : base(0, CardType.Skill, CardRarity.Token, TargetType.Self)
//     {
//     }
//     public static async Task<IEnumerable<Soul>> CreateInHand(Player owner, int amount, ICombatState combatState)
//     {
//         IEnumerable<Soul> souls = Create(owner, amount, combatState);
//         await CardPileCmd.AddGeneratedCardsToCombat(souls, PileType.Hand, owner);
//         return souls;
//     }
//     public static IEnumerable<Soul> Create(Player owner, int amount, ICombatState combatState)
//     {
//         List<Soul> list = new List<Soul>();
//         for (int i = 0; i < amount; i++)
//         {
//             list.Add(combatState.CreateCard<Soul>(owner));
//         }
//         return list;
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Soul;

impl Hooks<CardUid> for Soul {}

// `Soul.CreateInHand` / `Soul.Create` (static factories) are used by the Necrobinder package only;
// see `port/core_requests/cards-shared.md` (`static-card-factories`).
impl CardBehavior for Soul {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
