// PORT-STATUS: done
//! `TheScythe` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheScythe.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade, AfterDowngraded
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheScythe : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private const int _baseDamage = 13;
//     private int _currentDamage = 13;
//     private int _increasedDamage;
//     [SavedProperty]
//     public int CurrentDamage
//     {
//         get
//         {
//             return _currentDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _currentDamage = value;
//             DynamicVars.Damage.BaseValue = _currentDamage;
//         }
//     }
//     [SavedProperty]
//     public int IncreasedDamage
//     {
//         get
//         {
//             return _increasedDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _increasedDamage = value;
//         }
//     }
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(CurrentDamage, ValueProp.Move),
//         new IntVar("Increase", 4m)
//     });
//     public TheScythe()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         int intValue = DynamicVars["Increase"].IntValue;
//         BuffFromPlay(intValue);
//         (DeckVersion as TheScythe)?.BuffFromPlay(intValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Increase"].UpgradeValueBy(1m);
//     }
//     protected override void AfterDowngraded()
//     {
//         UpdateDamage();
//     }
//     private void BuffFromPlay(int extraDamage)
//     {
//         IncreasedDamage += extraDamage;
//         UpdateDamage();
//     }
//     private void UpdateDamage()
//     {
//         CurrentDamage = 13 + IncreasedDamage;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheScythe;

/// `_baseDamage`
const BASE_DAMAGE: i32 = 13;
/// `_increasedDamage` (`[SavedProperty] IncreasedDamage`)
const INCREASED_DAMAGE: usize = 0;
// `_currentDamage` (`[SavedProperty] CurrentDamage`) is always `13 + IncreasedDamage` and is mirrored into the
// `Damage` var by its setter, so the var itself is the field.

/// `UpdateDamage`: `CurrentDamage = 13 + IncreasedDamage` (the setter writes `DynamicVars.Damage.BaseValue`).
fn update_damage(g: &mut Game, c: CardUid) {
    let current = BASE_DAMAGE + g.card(c).state[INCREASED_DAMAGE];
    g.card_mut(c).set_var(Var::Damage, Dec::from_i32(current));
}

/// `BuffFromPlay`
fn buff_from_play(g: &mut Game, c: CardUid, extra_damage: i32) {
    g.card_mut(c).state[INCREASED_DAMAGE] += extra_damage;
    update_damage(g, c);
}

impl Hooks<CardUid> for TheScythe {}

impl CardBehavior for TheScythe {
    /// `CanonicalVars` builds `new DamageVar(CurrentDamage, ..)` from the field initialiser (13); the generated
    /// table has 0 for it, so the initial value is set here.
    fn after_created(&self, g: &mut Game, me: CardUid) {
        update_damage(g, me);
    }

    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let int_value = cx.card(me).var_int(Var::Increase);
        buff_from_play(cx.g, me, int_value);
        if let Some(deck) = cx.card(me).deck_version {
            buff_from_play(cx.g, deck, int_value);
        }
        Ok(())
    }

    fn after_downgraded(&self, g: &mut Game, me: CardUid) {
        update_damage(g, me);
    }
}
