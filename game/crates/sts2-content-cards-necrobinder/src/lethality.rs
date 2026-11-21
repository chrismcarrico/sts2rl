// PORT-STATUS: done
//! `Lethality` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Lethality.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Lethality : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Ethereal);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<LethalityPower>(50m));
//     public Lethality()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<LethalityPower>(choiceContext, Owner.Creature, DynamicVars["LethalityPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["LethalityPower"].UpgradeValueBy(25m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Lethality;

impl Hooks<CardUid> for Lethality {}

impl CardBehavior for Lethality {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::LethalityPower, cx.owner_creature(me), cx.card(me).var(Var::LethalityPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
