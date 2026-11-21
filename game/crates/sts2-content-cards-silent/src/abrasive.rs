// PORT-STATUS: done
//! `Abrasive` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Abrasive.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Abrasive : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<DexterityPower>(),
//         HoverTipFactory.FromPower<ThornsPower>()
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Sly);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<ThornsPower>(4m),
//         new PowerVar<DexterityPower>(1m)
//     });
//     public Abrasive()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<DexterityPower>(choiceContext, Owner.Creature, DynamicVars.Dexterity.BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<ThornsPower>(choiceContext, Owner.Creature, DynamicVars["ThornsPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["ThornsPower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Abrasive;

impl Hooks<CardUid> for Abrasive {}

impl CardBehavior for Abrasive {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::DexterityPower, p, cx.card(me).var(Var::DexterityPower), Some(p), Some(me))?;
        PowerCmd::apply(cx, PowerId::ThornsPower, p, cx.card(me).var(Var::ThornsPower), Some(p), Some(me))?;
        Ok(())
    }
}
