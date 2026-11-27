// PORT-STATUS: done
//! `Snap` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Snap.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Snap : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new OstyDamageVar(7m, ValueProp.Move));
//     public Snap()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//         CardModel cardModel = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: (CardModel c) => !c.Keywords.Contains(CardKeyword.Retain), source: this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.ApplyKeyword(cardModel, CardKeyword.Retain);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Snap;

impl Hooks<CardUid> for Snap {}

impl CardBehavior for Snap {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if cx.is_osty_alive_of(cx.owner(me)) {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting(cx.g, target).execute(cx)?;
        }
        let filter = |g: &Game, c: CardUid| !card::has_keyword(g, c, Keywords::RETAIN);
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), Some(&filter), ModelRef::Card(me))?;
        if let Some(&c) = sel.first() {
            CardCmd::apply_keyword(cx.g, c, Keywords::RETAIN);
        }
        Ok(())
    }
}
