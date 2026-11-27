// PORT-STATUS: done
//! `Chaos` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Chaos.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Chaos : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Channeling));
//     public Chaos()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//         {
//             await OrbCmd.Channel(choiceContext, OrbModel.GetRandomOrb(Owner.RunState.Rng.CombatOrbGeneration).ToMutable(), Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Chaos;

impl Hooks<CardUid> for Chaos {}

impl CardBehavior for Chaos {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let mut i = 0;
        while i < cx.card(me).var_int(Var::Repeat) {
            let orb = OrbCmd::get_random_orb(cx.rng(Stream::CombatOrbs));
            OrbCmd::channel(cx, cx.owner(me), orb)?;
            i += 1;
        }
        Ok(())
    }
}
