// PORT-STATUS: done
//! `CorrosiveWave` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CorrosiveWave.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CorrosiveWave : CardModel
// {
//     private const string _powerKey = "CorrosiveWave";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CorrosiveWave", 2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public CorrosiveWave()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<CorrosiveWavePower>(choiceContext, Owner.Creature, DynamicVars["CorrosiveWave"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["CorrosiveWave"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CorrosiveWave;

impl Hooks<CardUid> for CorrosiveWave {}

impl CardBehavior for CorrosiveWave {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::CorrosiveWavePower, p, cx.card(me).var(Var::CorrosiveWave), Some(p), Some(me))?;
        Ok(())
    }
}
