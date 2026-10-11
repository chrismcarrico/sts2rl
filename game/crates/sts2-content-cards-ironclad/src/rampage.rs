// PORT-STATUS: done
//! `Rampage` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rampage.cs`
//
// Other overrides: OnPlay, AfterDowngraded, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rampage : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private decimal _extraDamageFromPlays;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(9m, ValueProp.Move),
//         new DynamicVar("Increase", 5m)
//     });
//     private decimal ExtraDamageFromPlays
//     {
//         get
//         {
//             return _extraDamageFromPlays;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamageFromPlays = value;
//         }
//     }
//     public Rampage()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         DynamicVars.Damage.BaseValue += DynamicVars["Increase"].BaseValue;
//         ExtraDamageFromPlays += DynamicVars["Increase"].BaseValue;
//     }
//     protected override void AfterDowngraded()
//     {
//         base.AfterDowngraded();
//         DynamicVars.Damage.BaseValue += ExtraDamageFromPlays;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Increase"].UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rampage;

/// `_extraDamageFromPlays`
const EXTRA_DAMAGE_FROM_PLAYS: usize = 0;

impl Hooks<CardUid> for Rampage {}

impl CardBehavior for Rampage {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let increase = cx.card(me).var(Var::Increase);
        cx.card_mut(me).add_var(Var::Damage, increase);
        // `Increase` is always a whole number (5, upgraded 9), so the decimal field fits the i32 slot exactly.
        cx.card_mut(me).state[EXTRA_DAMAGE_FROM_PLAYS] += increase.trunc_i32();
        Ok(())
    }

    fn after_downgraded(&self, g: &mut Game, me: CardUid) {
        let extra = Dec::from_i32(g.card(me).state[EXTRA_DAMAGE_FROM_PLAYS]);
        g.card_mut(me).add_var(Var::Damage, extra);
    }
}
