// PORT-STATUS: done
//! `UpMySleeve` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/UpMySleeve.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class UpMySleeve : CardModel
// {
//     private int _timesPlayedThisCombat;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     private int TimesPlayedThisCombat
//     {
//         get
//         {
//             return _timesPlayedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _timesPlayedThisCombat = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>());
//     public UpMySleeve()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//         {
//             await Shiv.CreateInHand(Owner, CombatState);
//             await Cmd.Wait(0.1f);
//         }
//         TimesPlayedThisCombat++;
//         EnergyCost.AddThisCombat(-1);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `_timesPlayedThisCombat` (written, never read by gameplay code).
const TIMES_PLAYED_THIS_COMBAT: usize = 0;

pub struct UpMySleeve;

impl Hooks<CardUid> for UpMySleeve {}

impl CardBehavior for UpMySleeve {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for _ in 0..cx.card(me).var_int(Var::Cards) {
            shared::shiv::create_one_in_hand(cx, cx.owner(me))?;
        }
        cx.card_mut(me).state[TIMES_PLAYED_THIS_COMBAT] += 1;
        cx.card_mut(me).cost.add_this_combat(-1);
        Ok(())
    }
}
