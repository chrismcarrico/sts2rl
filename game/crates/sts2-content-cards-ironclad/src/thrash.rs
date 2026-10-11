// PORT-STATUS: blocked
//! `Thrash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Thrash.cs`
//
// Other overrides: OnPlay, AfterDowngraded, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Thrash : CardModel
// {
//     private decimal _extraDamage;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(4m, ValueProp.Move));
//     private decimal ExtraDamage
//     {
//         get
//         {
//             return _extraDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamage = value;
//         }
//     }
//     public Thrash()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(2).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_thrash")
//             .Execute(choiceContext);
//         CardPile pile = PileType.Hand.GetPile(Owner);
//         CardModel cardModel = Owner.RunState.Rng.CombatCardSelection.NextItem(pile.Cards.Where((CardModel c) => c.Type == CardType.Attack));
//         if (cardModel != null)
//         {
//             decimal damage = 0m;
//             if (cardModel.DynamicVars.ContainsKey("CalculatedDamage"))
//             {
//                 damage = cardModel.DynamicVars.CalculatedDamage.Calculate(null);
//             }
//             else if (cardModel.DynamicVars.ContainsKey("Damage"))
//             {
//                 damage = cardModel.DynamicVars.Damage.BaseValue;
//             }
//             else if (cardModel.DynamicVars.ContainsKey("OstyDamage"))
//             {
//                 damage = cardModel.DynamicVars.OstyDamage.BaseValue;
//             }
//             else
//             {
//                 Log.Warn(Id.Entry + " exhausted attack card " + cardModel.Id.Entry + " that did not have an appropriate damage var!");
//             }
//             damage = Hook.ModifyDamage(Owner.RunState, Owner.Creature.CombatState, null, Owner.Creature, damage, ValueProp.Move, cardModel, ModifyDamageHookType.All, CardPreviewMode.None, out IEnumerable<AbstractModel> _);
//             DynamicVars.Damage.BaseValue += damage;
//             ExtraDamage += damage;
//             await CardCmd.Exhaust(choiceContext, cardModel);
//         }
//     }
//     protected override void AfterDowngraded()
//     {
//         base.AfterDowngraded();
//         DynamicVars.Damage.BaseValue += ExtraDamage;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Thrash;

impl Hooks<CardUid> for Thrash {}

impl CardBehavior for Thrash {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(2).from_card(me).targeting(cx.g, target).execute(cx)?;
        let attacks: Vec<CardUid> = cx.combat().hand.iter().copied().filter(|c| cx.card(*c).ty() == CardType::Attack).collect();
        let card_model = cx.rng(Stream::CombatCardSelection).next_item(&attacks);
        if let Some(c) = card_model {
            let mut damage = Dec::ZERO;
            if cx.card(c).var_index(Var::CalculatedDamage).is_some() {
                damage = vars::calculate(cx.g, c, Var::CalculatedDamage, None);
            } else if cx.card(c).var_index(Var::Damage).is_some() {
                damage = cx.card(c).var(Var::Damage);
            } else if cx.card(c).var_index(Var::OstyDamage).is_some() {
                damage = cx.card(c).var(Var::OstyDamage);
            }
            damage = hook::modify_damage(cx.g, None, Some(cx.player_creature()), damage, ValueProp::MOVE, Some(c), hook::DamageHooks::ALL, hook::CardPreviewMode::None).0;
            cx.card_mut(me).add_var(Var::Damage, damage);
            // BLOCKED(core): card-decimal-state. `ExtraDamage += damage`: `damage` can be fractional (e.g. Weak
            // gives x0.75), which a card's `i32` state slots cannot hold. Nothing is recorded, so
            // `AfterDowngraded` (which re-adds `ExtraDamage` to `Damage`) is not ported either.
            CardCmd::exhaust(cx, c, false)?;
        }
        Ok(())
    }

    fn ported(&self) -> bool {
        false
    }
}
