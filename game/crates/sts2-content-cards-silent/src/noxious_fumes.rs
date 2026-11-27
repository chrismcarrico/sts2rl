// PORT-STATUS: done
//! `NoxiousFumes` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/NoxiousFumes.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class NoxiousFumes : CardModel
// {
//     private const string _poisonPerTurnKey = "PoisonPerTurn";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("PoisonPerTurn", 2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public NoxiousFumes()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<NoxiousFumesPower>(choiceContext, Owner.Creature, DynamicVars["PoisonPerTurn"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["PoisonPerTurn"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NoxiousFumes;

impl Hooks<CardUid> for NoxiousFumes {}

impl CardBehavior for NoxiousFumes {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::NoxiousFumesPower, p, cx.card(me).var(Var::PoisonPerTurn), Some(p), Some(me))?;
        Ok(())
    }
}
