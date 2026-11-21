// PORT-STATUS: done
//! `Spur` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Spur.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Spur : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Retain);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new SummonVar(3m),
//         new HealVar(5m)
//     });
//     public Spur()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, Necrobinder.GetSummonAnimIfApplicable(Owner.Character), Necrobinder.GetSummonDelayIfApplicable(Owner.Character));
//         await OstyCmd.Summon(choiceContext, Owner, DynamicVars.Summon.BaseValue, this);
//         await CreatureCmd.Heal(Owner.Osty, DynamicVars.Heal.BaseValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Summon.UpgradeValueBy(2m);
//         DynamicVars.Heal.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Spur;

impl Hooks<CardUid> for Spur {}

impl CardBehavior for Spur {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        OstyCmd::summon(cx, cx.owner(me), cx.card(me).var(Var::Summon), Some(ModelRef::Card(me)))?;
        // `CreatureCmd.Heal(Owner.Osty, ..)`: Osty exists after any non-zero summon. If a hook reduced the
        // summon to 0 and there never was an Osty, the C# dereferences null; here the heal is skipped.
        if let Some(osty) = cx.osty_of(cx.owner(me)) {
            CreatureCmd::heal(cx, osty, cx.card(me).var(Var::Heal))?;
        }
        Ok(())
    }
}
