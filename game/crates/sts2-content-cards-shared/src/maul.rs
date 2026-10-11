// PORT-STATUS: done
//! `Maul` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Maul.cs`
//
// Other overrides: OnPlay, OnUpgrade, AfterDowngraded
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Maul : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private decimal _extraDamageFromMaulPlays;
//     private decimal ExtraDamageFromMaulPlays
//     {
//         get
//         {
//             return _extraDamageFromMaulPlays;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamageFromMaulPlays = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new DynamicVar("Increase", 1m)
//     });
//     public Maul()
//         : base(1, CardType.Attack, CardRarity.Ancient, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(2).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitVfxNode((Creature t) => NScratchVfx.Create(t, goingRight: true))
//             .Execute(choiceContext);
//         IEnumerable<Maul> enumerable = Owner.PlayerCombatState.AllCards.OfType<Maul>();
//         decimal baseValue = DynamicVars["Increase"].BaseValue;
//         foreach (Maul item in enumerable)
//         {
//             item.BuffFromMaulPlay(baseValue);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars["Increase"].UpgradeValueBy(1m);
//     }
//     protected override void AfterDowngraded()
//     {
//         base.AfterDowngraded();
//         DynamicVars.Damage.BaseValue += ExtraDamageFromMaulPlays;
//     }
//     private void BuffFromMaulPlay(decimal extraDamage)
//     {
//         DynamicVars.Damage.BaseValue += extraDamage;
//         ExtraDamageFromMaulPlays += extraDamage;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Maul;

// `_extraDamageFromMaulPlays` is the card's `dec_state`.

impl Hooks<CardUid> for Maul {}

impl CardBehavior for Maul {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(2).from_card(me).targeting(cx.g, target).execute(cx)?;
        // LAZY: `AllCards.OfType<Maul>()` is enumerated here, after the attack.
        let enumerable: Vec<CardUid> =
            crate::helpers_cards_shared::all_cards(cx.g).into_iter().filter(|&c| cx.card(c).id == CardId::Maul).collect();
        let base_value = cx.card(me).var(Var::Increase);
        for item in enumerable {
            // BuffFromMaulPlay(extraDamage)
            let c = cx.card_mut(item);
            c.add_var(Var::Damage, base_value);
            c.dec_state += base_value;
        }
        Ok(())
    }
    fn after_downgraded(&self, g: &mut Game, me: CardUid) {
        let extra = g.card(me).dec_state;
        g.card_mut(me).add_var(Var::Damage, extra);
    }
}
