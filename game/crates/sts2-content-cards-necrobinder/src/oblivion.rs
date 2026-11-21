// PORT-STATUS: done
//! `Oblivion` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Oblivion.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Oblivion : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DoomPower>(3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public Oblivion()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<OblivionPower>(choiceContext, cardPlay.Target, DynamicVars.Doom.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Doom.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Oblivion;

impl Hooks<CardUid> for Oblivion {}

impl CardBehavior for Oblivion {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        PowerCmd::apply(cx, PowerId::OblivionPower, target, cx.card(me).var(Var::DoomPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
